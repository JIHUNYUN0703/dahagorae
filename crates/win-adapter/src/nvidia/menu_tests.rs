use super::*;
use dahagorae_core::{
    drivers::nvidia::Windows,
    hardware::{Feed, Inventory, Reading, Row},
};
use std::{
    cell::{Cell, RefCell},
    future::{pending, ready},
};

fn detected(name: &str, os: Windows) -> DriverGuide {
    let (edition, build) = match os {
        Windows::Ten => ("10", 19045),
        Windows::Eleven => ("11", 26100),
    };
    let mut inv = Inventory::default();
    let gpu = Row::default().with("Name", name);
    inv.set(Feed::Video, Reading::one(gpu.clone()));
    inv.set(
        Feed::Dxgi,
        Reading::one(
            gpu.with("VendorId", 0x10de)
                .with("Flags", 0)
                .with("Integrated", 0),
        ),
    );
    inv.set(
        Feed::OperatingSystem,
        Reading::one(
            Row::default()
                .with("Caption", format!("Microsoft Windows {edition} Pro"))
                .with("BuildNumber", build)
                .with("Version", format!("10.0.{build}"))
                .with("OSArchitecture", "64-bit")
                .with("ProductType", 1)
                .with("NativeX64", 1)
                .with("PCSystemType", if name.contains("Laptop") { 2 } else { 1 }),
        ),
    );
    drivers::from_inventory(&inv).remove(0)
}

// Deliberately different from the offline snapshot. Include one synthetic
// SKU to make sure a matching static product is never a prerequisite.
fn mock_menu(menu: Lookup) -> Vec<u8> {
    let (parent, entries): (u16, &[(u16, &str)]) = match menu {
        Lookup::Series => (
            1,
            &[
                (731, "GeForce RTX 50 Series"),
                (733, "GeForce RTX 50 Series (Notebooks)"),
            ],
        ),
        Lookup::Products(731) => (
            731,
            &[
                (2070, "NVIDIA GeForce RTX 5070"),
                (2068, "NVIDIA GeForce RTX 5070 Ti"),
                (2099, "NVIDIA GeForce RTX 5070 SUPER"),
            ],
        ),
        Lookup::Products(733) => (733, &[(2075, "NVIDIA GeForce RTX 5070 Ti Laptop GPU")]),
        other => panic!("unexpected request: {other:?}"),
    };
    menu_xml(parent, entries)
}

fn menu_xml(parent: u16, entries: &[(u16, &str)]) -> Vec<u8> {
    let mut xml = "<LookupValueSearch><LookupValues>".to_owned();
    for (id, name) in entries {
        xml.push_str(&format!(r#"<LookupValue ParentID="{parent}"><Name>{name}</Name><Value>{id}</Value></LookupValue>"#));
    }
    (xml + "</LookupValues></LookupValueSearch>").into_bytes()
}

fn reply(req: Mapping<'_>, channel: Channel) -> Result<DriverLink, Failure> {
    let (id, title) = match channel {
        Channel::GameReady => ("12345", "GeForce Game Ready Driver"),
        Channel::Studio => ("12346", "NVIDIA Studio Driver"),
        Channel::Security => ("12347", "GeForce Security Update Driver"),
    };
    let body = serde_json::json!({
        "Success":"1",
        "Request":[{"psid":req.psid.to_string(), "pfid":req.pfid.to_string(),
            "osID":req.os.id().to_string(), "languageCode":"1042", "theUserRequestedCRD":channel.crd()}],
        "IDS":[{"downloadInfo":{
            "Success":"1", "ID":id, "Version":"600.72", "Name":title, "IsCRD":channel.crd(),
            "IsActive":"1", "IsBeta":"0", "IsDC":"1", "Is64Bit":"1",
            "OSList":[{"OSName":"Windows 10 64-bit"},{"OSName":"Windows 11"}],
            "series":[{"seriesname":req.series,"products":[{"productName":req.product}]}],
            "DetailsURL":format!("https://www.nvidia.com/ko-kr/drivers/details/{id}/")
        }}]
    });
    req.parse(channel, &serde_json::to_vec(&body).unwrap())
}

#[tokio::test]
async fn live_ids_win_and_only_the_menus_are_cached_across_clicks_and_os_versions() {
    let cache = MenuCache::default();
    let menus = RefCell::new(vec![]);
    let searches = RefCell::new(vec![]);
    for (model, os, expected) in [
        ("RTX 5070 Ti", Windows::Eleven, (731, 2068, 135)),
        ("RTX 5070 Ti", Windows::Ten, (731, 2068, 57)),
        ("RTX 5070", Windows::Eleven, (731, 2070, 135)),
        ("RTX 5070 SUPER", Windows::Eleven, (731, 2099, 135)),
        ("RTX 5070 Ti Laptop GPU", Windows::Ten, (733, 2075, 57)),
    ] {
        let mut guides = [detected(model, os)];
        if model == "RTX 5070 SUPER" {
            assert!(guides[0].request.is_none());
        }
        resolve(
            &mut guides,
            Instant::now() + LIMIT,
            &cache,
            |query| {
                menus.borrow_mut().push(lookup::url(query));
                ready(Ok(mock_menu(query)))
            },
            |req, channel| {
                assert_eq!((req.psid, req.pfid, req.os.id()), expected);
                searches.borrow_mut().push(channel);
                ready(reply(req, channel))
            },
        )
        .await;
        assert_eq!(guides[0].links.len(), 3);
        assert_eq!(guides[0].failure, None);
        assert!(guides[0].selection.as_deref().unwrap().contains(model));
        assert_eq!(searches.take(), [Channel::GameReady, Channel::Studio]);
    }
    assert_eq!(
        menus.into_inner(),
        [
            "https://www.nvidia.com/Download/API/lookupValueSearch.aspx?TypeID=2",
            "https://www.nvidia.com/Download/API/lookupValueSearch.aspx?TypeID=3&ParentID=731",
            "https://www.nvidia.com/Download/API/lookupValueSearch.aspx?TypeID=3&ParentID=733",
        ]
    );
}

#[tokio::test]
async fn every_requested_generation_uses_live_ids_and_its_supported_channels() {
    // Shorter labels precede their variants. All IDs deliberately differ
    // from the fallback, so silently skipping either XML lookup fails.
    let families: &[(u16, &str, &[&str])] = &[
        (
            731,
            "GeForce RTX 50 Series",
            &[
                "RTX 5090",
                "RTX 5080",
                "RTX 5070",
                "RTX 5070 Ti",
                "RTX 5060",
                "RTX 5060 Ti",
            ],
        ),
        (
            733,
            "GeForce RTX 50 Series (Notebooks)",
            &["RTX 5080 Laptop GPU"],
        ),
        (
            727,
            "GeForce RTX 40 Series",
            &[
                "RTX 4090",
                "RTX 4080",
                "RTX 4080 SUPER",
                "RTX 4070",
                "RTX 4070 Ti",
                "RTX 4070 SUPER",
                "RTX 4070 Ti SUPER",
                "RTX 4060",
                "RTX 4060 Ti",
            ],
        ),
        (
            729,
            "GeForce RTX 40 Series (Notebooks)",
            &["RTX 4060 Laptop GPU"],
        ),
        (
            720,
            "GeForce RTX 30 Series",
            &["RTX 3080", "RTX 3080 Ti", "RTX 3060"],
        ),
        (
            723,
            "GeForce RTX 30 Series (Notebooks)",
            &["RTX 3080 Ti Laptop GPU"],
        ),
        (
            707,
            "GeForce RTX 20 Series",
            &[
                "RTX 2080",
                "RTX 2080 Ti",
                "RTX 2080 SUPER",
                "RTX 2070",
                "RTX 2070 SUPER",
                "RTX 2060",
                "RTX 2060 SUPER",
            ],
        ),
        (
            711,
            "GeForce RTX 20 Series (Notebooks)",
            &[
                "RTX 2080",
                "RTX 2080 SUPER",
                "RTX 2070",
                "RTX 2070 SUPER",
                "RTX 2060",
                "RTX 2050",
            ],
        ),
        (
            712,
            "GeForce 16 Series",
            &[
                "GTX 1660",
                "GTX 1660 Ti",
                "GTX 1660 SUPER",
                "GTX 1650",
                "GTX 1650 SUPER",
                "GTX 1630",
            ],
        ),
        (
            715,
            "GeForce GTX 16 Series (Notebooks)",
            &["GTX 1660 Ti", "GTX 1650", "GTX 1650 Ti"],
        ),
        (
            701,
            "GeForce 10 Series",
            &[
                "GTX 1080",
                "GTX 1080 Ti",
                "GTX 1070",
                "GTX 1070 Ti",
                "GTX 1060",
                "GTX 1050",
                "GTX 1050 Ti",
            ],
        ),
        (
            702,
            "GeForce 10 Series (Notebooks)",
            &[
                "GTX 1080",
                "GTX 1070",
                "GTX 1060",
                "GTX 1050",
                "GTX 1050 Ti",
            ],
        ),
    ];
    let cache = MenuCache::default();
    let requests = RefCell::new(Vec::new());
    let load = |menu| {
        requests.borrow_mut().push(menu);
        let (parent, rows) = match menu {
            Lookup::Series => (
                1,
                families
                    .iter()
                    .map(|&(id, name, _)| (id, name))
                    .collect::<Vec<_>>(),
            ),
            Lookup::Products(id) => {
                let (_, _, models) = families.iter().find(|f| f.0 == id).unwrap();
                (
                    id,
                    models
                        .iter()
                        .enumerate()
                        .map(|(i, &name)| (id * 10 + i as u16, name))
                        .collect(),
                )
            }
        };
        ready(Ok(menu_xml(parent, &rows)))
    };
    for &(series_id, series, models) in families {
        for (i, &model) in models.iter().enumerate() {
            for (os, os_id) in [(Windows::Ten, 57), (Windows::Eleven, 135)] {
                // Older notebook labels in the menu omit the mobile suffix.
                let qualifier = if series.ends_with("(Notebooks)") && !model.contains("Laptop") {
                    if os == Windows::Ten {
                        " Notebook"
                    } else {
                        " Laptop GPU"
                    }
                } else {
                    ""
                };
                let mut rows = [detected(&format!("NVIDIA GeForce {model}{qualifier}"), os)];
                let offline = rows[0].request.unwrap();
                let product_id = series_id * 10 + i as u16;
                resolve(
                    &mut rows,
                    Instant::now() + LIMIT,
                    &cache,
                    load,
                    |req, channel| {
                        assert_ne!((req.psid, req.pfid), (offline.psid, offline.pfid));
                        assert_eq!(
                            (req.psid, req.pfid, req.os.id()),
                            (series_id, product_id, os_id),
                            "{model}"
                        );
                        assert_eq!((req.series, req.product), (series, model));
                        let url = search_url(req, channel);
                        assert!(url.contains(&format!(
                            "&psid={series_id}&pfid={product_id}&osID={os_id}&"
                        )));
                        ready(reply(req, channel))
                    },
                )
                .await;
                let guide = &rows[0];
                assert_eq!(guide.failure, None, "{model}");
                let expected: &[Channel] = if matches!(series_id, 701 | 702) {
                    &[Channel::Security]
                } else {
                    &[Channel::GameReady, Channel::Studio]
                };
                assert_eq!(guide.links.len(), expected.len() + 1, "{model}");
                for (link, channel) in guide.links.iter().zip(expected) {
                    assert_eq!(&link.release.as_ref().unwrap().channel, channel, "{model}");
                }
                assert!(guide.links[expected.len()].manual);
            }
        }
    }
    let expected = std::iter::once(Lookup::Series)
        .chain(families.iter().map(|f| Lookup::Products(f.0)))
        .collect::<Vec<_>>();
    assert_eq!(requests.into_inner(), expected);
}

#[tokio::test]
async fn simultaneous_requests_share_menu_loads_and_bad_responses_are_retried() {
    let cache = MenuCache::default();
    let model = detected("RTX 5070", Windows::Eleven).target.unwrap();
    let calls = &Cell::new(0);
    let load = |query| async move {
        calls.set(calls.get() + 1);
        tokio::task::yield_now().await;
        if calls.get() == 2 {
            Ok(b"invalid XML".to_vec())
        } else {
            Ok(mock_menu(query))
        }
    };
    assert!(cache.lookup(&model, &load).await.is_err());
    let (a, b) = tokio::join!(cache.lookup(&model, &load), cache.lookup(&model, &load));
    assert_eq!(a.unwrap().pfid, 2070);
    assert_eq!(b.unwrap().psid, 731);
    assert_eq!(calls.get(), 3);
}

#[tokio::test]
async fn incomplete_but_well_formed_menus_are_not_cached_as_successes() {
    let cache = MenuCache::default();
    let calls = RefCell::new(Vec::new());
    let target = detected("RTX 5070 Ti", Windows::Eleven).target.unwrap();
    let load = |query| {
        let mut calls = calls.borrow_mut();
        calls.push(query);
        let xml = String::from_utf8(mock_menu(query)).unwrap();
        ready(Ok(match calls.len() {
            1 => xml.replace("GeForce RTX 50 Series", "GeForce RTX 40 Series"),
            3 => xml.replace("RTX 5070 Ti", "RTX 5080"),
            _ => xml,
        }
        .into_bytes()))
    };
    for _ in 0..2 {
        assert_eq!(
            cache.lookup(&target, &load).await,
            Err(Failure::InvalidResult)
        );
    }
    for _ in 0..2 {
        let live = cache.lookup(&target, &load).await.unwrap();
        assert_eq!((live.psid, live.pfid), (731, 2068));
    }
    assert_eq!(
        calls.into_inner(),
        [
            Lookup::Series,
            Lookup::Series,
            Lookup::Products(731),
            Lookup::Products(731),
        ]
    );
}

#[tokio::test]
async fn slow_or_failed_menus_leave_time_for_the_exact_offline_fallback() {
    for slow in [false, true] {
        let mut rows = [detected("RTX 4070 Ti SUPER", Windows::Eleven)];
        let searches = Cell::new(0);
        resolve(
            &mut rows,
            Instant::now() + Duration::from_millis(300),
            &MenuCache::default(),
            |_| async {
                if slow {
                    pending::<()>().await;
                }
                Err(Failure::Unavailable)
            },
            |req, channel| {
                assert_eq!((req.psid, req.pfid), (127, 1040));
                searches.set(searches.get() + 1);
                ready(reply(req, channel))
            },
        )
        .await;
        assert_eq!(searches.get(), 2);
        assert_eq!(rows[0].links.len(), 3);
        assert_eq!(rows[0].failure, None);
    }
}

#[tokio::test]
async fn missing_variant_never_uses_a_shorter_name_or_an_old_result() {
    let mut rows = [detected("RTX 5070 Ti SUPER", Windows::Ten)];
    assert!(rows[0].target.is_some());
    assert!(rows[0].request.is_none());
    let old = detected("RTX 5070 Ti", Windows::Ten).request.unwrap();
    rows[0].links.push(reply(old, Channel::GameReady).unwrap());
    for online in [true, false] {
        resolve(
            &mut rows,
            Instant::now() + LIMIT,
            &MenuCache::default(),
            |menu| {
                ready(if online {
                    Ok(mock_menu(menu))
                } else {
                    Err(Failure::Unavailable)
                })
            },
            |_, _| -> std::future::Ready<_> { panic!("no matching SKU") },
        )
        .await;
        assert!(rows[0].selection.is_none());
        assert_eq!(rows[0].links.len(), 1);
        assert!(rows[0].links[0].manual);
        assert_eq!(
            rows[0].links[0].url(),
            "https://www.nvidia.com/ko-kr/geforce/drivers/#manualSearchForm"
        );
    }
}

#[tokio::test]
async fn pascal_uses_offline_ids_when_the_menu_fails_and_falls_back_to_manual_on_bad_results() {
    let mut rows = [detected("GeForce GTX 1070 Ti", Windows::Ten)];
    for success in [true, false] {
        resolve(
            &mut rows,
            Instant::now() + LIMIT,
            &MenuCache::default(),
            |_| ready(Err(Failure::Unavailable)),
            |req, channel| {
                assert_eq!((req.psid, req.pfid, req.os.id()), (101, 859, 57));
                assert_eq!(channel, Channel::Security);
                assert!(search_url(req, channel).contains("&upCRD=0&"));
                ready(if success {
                    reply(req, channel)
                } else {
                    Err(Failure::InvalidResult)
                })
            },
        )
        .await;
        assert_eq!(
            rows[0].failure,
            (!success).then_some(Failure::InvalidResult)
        );
        assert_eq!(rows[0].links.len(), if success { 2 } else { 1 });
        assert!(rows[0].links.last().unwrap().manual);
    }
}

async fn check_live_menus(samples: &[(&str, Windows, u16, u16)]) {
    for &(model, os, psid, pfid) in samples {
        let mut input = detected(&format!("NVIDIA GeForce {model}"), os);
        // Prevent an outage or a parse error from being hidden by the snapshot.
        let fallback = input.request.take().unwrap();
        let start = Instant::now();
        let rows = lookup(Some(vec![input])).await;
        let result = &rows[0];
        let mapped = MENUS
            .lookup(result.target.as_ref().unwrap(), &|_| {
                ready(Err(Failure::Unavailable))
            })
            .await
            .unwrap_or_else(|err| panic!("{model}: menu not cached: {err:?}"));
        println!(
            "{model} psid={} pfid={} osID={} elapsed={:?} {}",
            mapped.psid,
            mapped.pfid,
            mapped.os.id(),
            start.elapsed(),
            serde_json::to_string(&result.links).unwrap()
        );
        assert_eq!(
            (mapped.psid, mapped.pfid, mapped.os.id()),
            (psid, pfid, os.id())
        );
        assert_eq!(mapped, fallback, "{model}");
        super::tests::check_releases(result, psid);
    }
}

#[tokio::test]
#[ignore = "Synthetic Windows 11 desktop GPUs and live NVIDIA XML + read-only driver metadata."]
async fn live_nvidia_dynamic_desktop_results() {
    check_live_menus(&[
        ("RTX 5080", Windows::Eleven, 131, 1065),
        ("RTX 4070 Ti SUPER", Windows::Eleven, 127, 1040),
        ("RTX 3080 Ti", Windows::Eleven, 120, 964),
        ("RTX 3060", Windows::Eleven, 120, 942),
    ])
    .await;
}

#[tokio::test]
#[ignore = "Read-only NVIDIA XML and current driver pages, including Pascal security updates."]
async fn live_nvidia_gtx10_gtx16_rtx20_results() {
    check_live_menus(&[
        ("GTX 1080 Ti", Windows::Ten, 101, 845),
        ("GTX 1060 6GB", Windows::Eleven, 101, 817),
        ("GTX 1050 Ti Notebook", Windows::Ten, 102, 836),
        ("GTX 1660 SUPER", Windows::Eleven, 112, 910),
        ("GTX 1660 Ti Laptop GPU", Windows::Eleven, 115, 899),
        ("RTX 2080 Ti", Windows::Eleven, 107, 877),
        ("RTX 2080 SUPER Notebook", Windows::Eleven, 111, 919),
    ])
    .await;
}
