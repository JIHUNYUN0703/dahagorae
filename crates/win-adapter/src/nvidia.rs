//! Read-only NVIDIA lookups, triggered only by the GPU driver button.
//! A single deadline covers detection, product menus and all driver channels.
//! No installer or response URL is opened.
mod lookup;
#[cfg(test)]
mod menu_tests;
use crate::hardware;
use dahagorae_core::drivers::{
    self, DriverGuide, DriverLink,
    nvidia::{Channel, Failure, Lookup, Mapping},
};
use lookup::MenuCache;
use reqwest::{Client, StatusCode, redirect::Policy};
use std::{sync::LazyLock, time::Duration};
use tokio::time::{Instant, timeout_at};

const SERVICE: &str =
    "https://gfwsl.geforce.com/services_toolkit/services/com/nvidia/services/AjaxDriverService.php";
const LIMIT: Duration = Duration::from_secs(5);
const MENU_LIMIT: Duration = Duration::from_secs(2);
static MENUS: LazyLock<MenuCache> = LazyLock::new(MenuCache::default);
const MAX_RESPONSE: usize = 256 * 1024;

fn search_url(request: Mapping<'_>, channel: Channel) -> String {
    // Separate searches: the first two rows of the combined feed can
    // belong to the same branch. isWHQL=1 would also omit Studio releases.
    format!(
        "{SERVICE}?func=DriverManualLookup&psid={}&pfid={}&osID={}&languageCode=1042&isWHQL=0&beta=0&dltype=-1&dch=1&upCRD={}&qnf=null&ctk=null&sort1=0&numberOfResults=1",
        request.psid,
        request.pfid,
        request.os.id(),
        channel.crd()
    )
}

fn network_error(err: reqwest::Error) -> Failure {
    if err.is_timeout() {
        Failure::Timeout
    } else {
        Failure::Unavailable
    }
}

async fn read_body(client: &Client, url: String) -> Result<Vec<u8>, Failure> {
    let mut response = client.get(url).send().await.map_err(network_error)?;
    if response.status() != StatusCode::OK {
        return Err(Failure::Unavailable);
    }
    if response
        .content_length()
        .is_some_and(|n| n > MAX_RESPONSE as u64)
    {
        return Err(Failure::InvalidResult);
    }
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(network_error)? {
        if chunk.len() > MAX_RESPONSE - body.len() {
            return Err(Failure::InvalidResult);
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

async fn resolve<'a, L, LFut, F, Fut>(
    guides: &mut [DriverGuide],
    deadline: Instant,
    menus: &'a MenuCache,
    load: L,
    fetch: F,
) where
    L: Fn(Lookup) -> LFut,
    LFut: Future<Output = Result<Vec<u8>, Failure>>,
    F: Fn(Mapping<'a>, Channel) -> Fut,
    Fut: Future<Output = Result<DriverLink, Failure>>,
{
    for guide in guides {
        let Some(target) = &guide.target else {
            continue;
        };
        // Never leave an old result visible after a refresh fails.
        guide.links.retain(|link| link.release.is_none());
        guide.failure = None;
        // Leave at least half the remaining budget for driver searches,
        // including when the menu service is unreachable.
        let now = Instant::now();
        let menu_budget = MENU_LIMIT.min(deadline.saturating_duration_since(now) / 2);
        let live = if menu_budget.is_zero() {
            None
        } else {
            timeout_at(now + menu_budget, menus.lookup(target, &load))
                .await
                .ok()
                .and_then(Result::ok)
        };
        let Some(request) = live.or(guide.request) else {
            // Neither source confirms this exact SKU. Keep the manual link
            // without fabricating a selection or launching a browser.
            guide.selection = None;
            continue;
        };
        guide.family = Some(request.series.to_owned());
        guide.selection = Some(request.selection());
        let releases = async {
            if request.security_only() {
                return Ok(vec![fetch(request, Channel::Security).await?]);
            }
            let (game, studio) = tokio::try_join!(
                fetch(request, Channel::GameReady),
                fetch(request, Channel::Studio),
            )?;
            if game.url() == studio.url() {
                return Err(Failure::InvalidResult);
            }
            Ok(vec![game, studio])
        };
        let result = if Instant::now() >= deadline {
            Err(Failure::Timeout)
        } else {
            timeout_at(deadline, releases)
                .await
                .unwrap_or(Err(Failure::Timeout))
        };
        match result {
            Ok(choices) => {
                guide.links.splice(0..0, choices);
            }
            Err(reason) => guide.failure = Some(reason),
        }
    }
}

/// An existing inspection provides the offline model mapping only. Refresh
/// versions on demand and leave the original inspection and card untouched.
pub async fn lookup(inspection: Option<Vec<DriverGuide>>) -> Vec<DriverGuide> {
    let deadline = Instant::now() + LIMIT;
    let mut guides = match inspection {
        Some(guides) => guides,
        None => match timeout_at(deadline, hardware::driver_guides()).await {
            Ok(guides) => guides,
            Err(_) => return vec![drivers::guide(None)],
        },
    };
    if !guides.iter().any(|g| g.target.is_some()) {
        return guides;
    }
    let client = Client::builder()
        .https_only(true)
        .redirect(Policy::none())
        .user_agent("Dahagorae/0.3 (Windows desktop)")
        .timeout(LIMIT)
        .build();
    let client = &client;
    resolve(
        &mut guides,
        deadline,
        &MENUS,
        |menu| async move {
            let client = client.as_ref().map_err(|_| Failure::Unavailable)?;
            read_body(client, lookup::url(menu)).await
        },
        |request, channel| async move {
            let client = client.as_ref().map_err(|_| Failure::Unavailable)?;
            let body = read_body(client, search_url(request, channel)).await?;
            request.parse(channel, &body)
        },
    )
    .await;
    guides
}

#[cfg(test)]
mod tests {
    use super::*;
    use dahagorae_core::drivers::nvidia::{Release, Request, Target, Windows};
    use std::future::{pending, ready};

    fn detected(model: &str, pc_type: u64, os: Windows) -> DriverGuide {
        let mut row = drivers::guide(Some(model));
        let request = Request::for_model(model, Some(pc_type), os).unwrap();
        row.target = Target::for_model(model, Some(pc_type), os);
        row.request = Some(request);
        row.selection = Some(request.selection());
        row
    }

    fn desktop() -> DriverGuide {
        detected("NVIDIA GeForce RTX 3060", 1, Windows::Eleven)
    }

    #[test]
    fn queries_include_only_fixed_search_options_and_mapped_ids() {
        for (gpu, os, expected) in [
            ("RTX 3060", Windows::Eleven, "psid=120&pfid=942&osID=135"),
            (
                "RTX 3060 Laptop GPU",
                Windows::Ten,
                "psid=123&pfid=940&osID=57",
            ),
            (
                "RTX 4070 Ti SUPER",
                Windows::Eleven,
                "psid=127&pfid=1040&osID=135",
            ),
        ] {
            let request = Request::for_model(gpu, None, os).unwrap();
            for (channel, crd) in [(Channel::GameReady, "0"), (Channel::Studio, "1")] {
                let url = search_url(request, channel);
                assert_eq!(
                    url,
                    format!(
                        "{SERVICE}?func=DriverManualLookup&{expected}&languageCode=1042&isWHQL=0&beta=0&dltype=-1&dch=1&upCRD={crd}&qnf=null&ctk=null&sort1=0&numberOfResults=1"
                    )
                );
            }
        }
    }

    #[tokio::test]
    async fn unsupported_and_other_vendors_never_make_a_request() {
        let mut rows = [
            drivers::guide(None),
            drivers::guide(Some("Intel Arc A750")),
            drivers::guide(Some("AMD Radeon RX 6600")),
            drivers::guide(Some("NVIDIA RTX A4000")),
            drivers::guide(Some("RTX 3060 Ti SUPER")),
        ];
        resolve(
            &mut rows,
            Instant::now() + LIMIT,
            &MenuCache::default(),
            |_| -> std::future::Ready<_> { panic!("a manual guide cannot issue a menu lookup") },
            |_, _| -> std::future::Ready<_> { panic!("a manual guide cannot issue a lookup") },
        )
        .await;
        assert!(
            rows.iter()
                .all(|r| r.failure.is_none() && !r.links.is_empty())
        );
    }

    #[tokio::test]
    async fn both_channels_share_one_deadline_and_drop_old_results() {
        let mut rows = [desktop(), desktop()];
        let mut previous = rows[0].links[0].clone();
        previous.release = Some(Release {
            channel: Channel::Studio,
            version: "500.00".to_owned(),
        });
        rows[0].links.insert(0, previous);
        let count = std::cell::Cell::new(0);
        resolve(
            &mut rows,
            Instant::now() + Duration::from_millis(25),
            &MenuCache::default(),
            |_| ready(Err(Failure::Unavailable)),
            |_, _| {
                count.set(count.get() + 1);
                pending()
            },
        )
        .await;
        assert_eq!(count.get(), 2);
        for row in rows {
            assert_eq!(row.failure, Some(Failure::Timeout));
            assert_eq!(row.links.len(), 1);
            assert!(row.links[0].manual && row.links[0].release.is_none());
        }
    }

    #[tokio::test]
    async fn no_partial_or_duplicate_results_are_published() {
        for reason in [Failure::Unavailable, Failure::InvalidResult] {
            let mut rows = [desktop()];
            resolve(
                &mut rows,
                Instant::now() + LIMIT,
                &MenuCache::default(),
                |_| ready(Err(Failure::Unavailable)),
                |_, channel| {
                    let result = if channel == Channel::Studio && reason == Failure::Unavailable {
                        Err(reason)
                    } else {
                        Ok(desktop().links.remove(0))
                    };
                    ready(result)
                },
            )
            .await;
            assert_eq!(rows[0].failure, Some(reason));
            assert_eq!(rows[0].links.len(), 1);
            assert!(rows[0].links[0].manual);
        }
    }

    pub(super) fn check_releases(row: &DriverGuide, psid: u16) {
        assert_eq!(row.failure, None, "{row:?}");
        let channels: &[Channel] = if matches!(psid, 101 | 102) {
            &[Channel::Security]
        } else {
            &[Channel::GameReady, Channel::Studio]
        };
        assert_eq!(row.links.len(), channels.len() + 1, "{row:?}");
        for (link, &channel) in row.links.iter().zip(channels) {
            assert_eq!(link.release.as_ref().unwrap().channel, channel);
            assert!(
                link.url()
                    .starts_with("https://www.nvidia.com/ko-kr/drivers/details/")
            );
        }
        assert!(row.links[channels.len()].manual);
    }

    #[tokio::test]
    #[ignore = "Read-only local GPU/OS and NVIDIA metadata. Requires a supported PC and internet."]
    async fn live_nvidia_driver_pages_only() {
        let start = Instant::now();
        let rows = lookup(None).await;
        println!(
            "Driver lookup {:?} {}",
            start.elapsed(),
            serde_json::to_string(&rows).unwrap()
        );
        assert!(rows.iter().any(|r| r.request.is_some()), "no mapped GPU");
        for row in rows.iter().filter(|r| r.request.is_some()) {
            check_releases(row, row.request.unwrap().psid);
        }
    }

    #[tokio::test]
    #[ignore = "Synthetic hardware, read-only NVIDIA metadata. Requires internet."]
    async fn live_nvidia_series_samples() {
        for (model, pc, os) in [
            ("GeForce GTX 1630", 1, Windows::Ten),
            ("GeForce GTX 1660 Ti", 2, Windows::Eleven),
            ("GeForce RTX 2060 SUPER", 1, Windows::Eleven),
            ("GeForce RTX 2070 SUPER", 2, Windows::Ten),
            ("GeForce RTX 3060 Ti", 1, Windows::Ten),
            ("GeForce RTX 3060 Laptop GPU", 2, Windows::Ten),
            ("GeForce RTX 4070 Ti SUPER", 1, Windows::Eleven),
            ("GeForce RTX 4080 Laptop GPU", 2, Windows::Eleven),
            ("NVIDIA GeForce RTX 5070 Ti", 1, Windows::Eleven),
            ("NVIDIA GeForce RTX 5090 Laptop GPU", 2, Windows::Ten),
        ] {
            let sample = detected(model, pc, os);
            let rows = lookup(Some(vec![sample])).await;
            println!(
                "{} {:?}",
                rows[0].selection.as_deref().unwrap(),
                rows[0].failure
            );
            check_releases(&rows[0], rows[0].request.unwrap().psid);
        }
    }
}
