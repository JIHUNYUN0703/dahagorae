//! Cache only the public product menus for the lifetime of this process.
//! A cancelled or failed load leaves the cell empty for the next click.
use dahagorae_core::drivers::nvidia::{Failure, Lookup, LookupValue, Mapping, Target};
use tokio::sync::OnceCell;

const ENDPOINT: &str = "https://www.nvidia.com/Download/API/lookupValueSearch.aspx";

pub(super) fn url(menu: Lookup) -> String {
    match menu {
        Lookup::Series => format!("{ENDPOINT}?TypeID=2"),
        Lookup::Products(id) => format!("{ENDPOINT}?TypeID=3&ParentID={id}"),
    }
}

struct Family {
    row: LookupValue,
    products: OnceCell<Vec<LookupValue>>,
}

#[derive(Default)]
pub(super) struct MenuCache {
    series: OnceCell<Vec<Family>>,
}

impl MenuCache {
    pub(super) async fn lookup<'a, F, Fut>(
        &'a self,
        target: &Target,
        load: &F,
    ) -> Result<Mapping<'a>, Failure>
    where
        F: Fn(Lookup) -> Fut,
        Fut: Future<Output = Result<Vec<u8>, Failure>>,
    {
        let series = self
            .series
            .get_or_try_init(|| async {
                let body = load(Lookup::Series).await?;
                let rows = Lookup::Series.parse(&body)?;
                // A truncated menu can still be valid XML. Do not let the
                // initial failed lookup pin an unusable menu until restart.
                if !rows.iter().any(|row| target.matches_series(row)) {
                    return Err(Failure::InvalidResult);
                }
                Ok::<_, Failure>(
                    rows.into_iter()
                        .map(|row| Family {
                            row,
                            products: OnceCell::new(),
                        })
                        .collect(),
                )
            })
            .await?;
        let family = series
            .iter()
            .find(|family| target.matches_series(&family.row))
            .ok_or(Failure::InvalidResult)?;
        let products = family
            .products
            .get_or_try_init(|| async {
                let query = Lookup::Products(family.row.id);
                let rows = query.parse(&load(query).await?)?;
                target
                    .resolve(&family.row, &rows)
                    .ok_or(Failure::InvalidResult)?;
                Ok::<_, Failure>(rows)
            })
            .await?;
        target
            .resolve(&family.row, products)
            .ok_or(Failure::InvalidResult)
    }
}
