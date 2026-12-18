use dahagorae_core::drivers::nvidia::{Failure, Lookup, LookupValue, Request, Target, Windows};

fn xml(parent: u16, entries: &[(u16, &str)]) -> String {
    let mut doc = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\r<LookupValueSearch>\r<LookupValues>\r",
    );
    for (id, name) in entries {
        doc.push_str(&format!(
            "<LookupValue RequiresProduct=\"True\" ParentID=\"{parent}\" IsSelectLess=\"False\">\r<Name>{name}</Name>\r<Value>{id}</Value>\r</LookupValue>\r"
        ));
    }
    doc + "</LookupValues>\r</LookupValueSearch>\r\n"
}

fn menu(kind: Lookup, parent: u16, entries: &[(u16, &str)]) -> Vec<LookupValue> {
    kind.parse(xml(parent, entries).as_bytes()).unwrap()
}

#[test]
fn exact_menus_and_fallback_agree_on_desktop_and_notebook_ids_for_both_windows() {
    // Intentionally put the short names before their Ti / SUPER variants.
    let series = menu(
        Lookup::Series,
        1,
        &[
            (131, "GeForce RTX 50 Series"),
            (133, "GeForce RTX 50 Series (Notebooks)"),
            (127, "GeForce RTX 40 Series"),
            (129, "GeForce RTX 40 Series (Notebooks)"),
            (120, "GeForce RTX 30 Series"),
            (123, "GeForce RTX 30 Series (Notebooks)"),
        ],
    );
    // NVIDIA TypeID=3, 2026-12-18. This independent fixture also checks
    // the spelling and parent of every 30/40/50 offline fallback.
    let cases = [
        (131, 1066, "NVIDIA GeForce RTX 5090"),
        (131, 1067, "NVIDIA GeForce RTX 5090 D"),
        (131, 1092, "NVIDIA GeForce RTX 5090 D v2"),
        (131, 1065, "NVIDIA GeForce RTX 5080"),
        (131, 1070, "NVIDIA GeForce RTX 5070"),
        (131, 1068, "NVIDIA GeForce RTX 5070 Ti"),
        (131, 1078, "NVIDIA GeForce RTX 5060"),
        (131, 1076, "NVIDIA GeForce RTX 5060 Ti"),
        (131, 1090, "NVIDIA GeForce RTX 5050"),
        (133, 1073, "NVIDIA GeForce RTX 5090 Laptop GPU"),
        (133, 1074, "NVIDIA GeForce RTX 5080 Laptop GPU"),
        (133, 1077, "NVIDIA GeForce RTX 5070 Laptop GPU"),
        (133, 1075, "NVIDIA GeForce RTX 5070 Ti Laptop GPU"),
        (133, 1079, "NVIDIA GeForce RTX 5060 Laptop GPU"),
        (133, 1091, "NVIDIA GeForce RTX 5050 Laptop GPU"),
        (127, 995, "NVIDIA GeForce RTX 4090"),
        (127, 1036, "NVIDIA GeForce RTX 4090 D"),
        (127, 999, "NVIDIA GeForce RTX 4080"),
        (127, 1041, "NVIDIA GeForce RTX 4080 SUPER"),
        (127, 1015, "NVIDIA GeForce RTX 4070"),
        (127, 1001, "NVIDIA GeForce RTX 4070 Ti"),
        (127, 1039, "NVIDIA GeForce RTX 4070 SUPER"),
        (127, 1040, "NVIDIA GeForce RTX 4070 Ti SUPER"),
        (127, 1023, "NVIDIA GeForce RTX 4060"),
        (127, 1022, "NVIDIA GeForce RTX 4060 Ti"),
        (129, 1004, "GeForce RTX 4090 Laptop GPU"),
        (129, 1005, "GeForce RTX 4080 Laptop GPU"),
        (129, 1006, "GeForce RTX 4070 Laptop GPU"),
        (129, 1007, "GeForce RTX 4060 Laptop GPU"),
        (129, 1008, "GeForce RTX 4050 Laptop GPU"),
        (120, 930, "GeForce RTX 3090"),
        (120, 985, "GeForce RTX 3090 Ti"),
        (120, 929, "GeForce RTX 3080"),
        (120, 964, "GeForce RTX 3080 Ti"),
        (120, 933, "GeForce RTX 3070"),
        (120, 965, "GeForce RTX 3070 Ti"),
        (120, 942, "GeForce RTX 3060"),
        (120, 934, "GeForce RTX 3060 Ti"),
        (120, 975, "GeForce RTX 3050"),
        (123, 938, "GeForce RTX 3080 Laptop GPU"),
        (123, 976, "GeForce RTX 3080 Ti Laptop GPU"),
        (123, 939, "GeForce RTX 3070 Laptop GPU"),
        (123, 979, "GeForce RTX 3070 Ti Laptop GPU"),
        (123, 940, "GeForce RTX 3060 Laptop GPU"),
        (123, 963, "GeForce RTX 3050 Laptop GPU"),
        (123, 962, "GeForce RTX 3050 Ti Laptop GPU"),
    ];
    for (expected_series, expected_product, name) in cases {
        let models: Vec<_> = cases
            .iter()
            .filter(|(id, _, _)| *id == expected_series)
            .map(|&(_, id, name)| (id, name))
            .collect();
        let products = menu(Lookup::Products(expected_series), expected_series, &models);
        let detected = name.split_once("GeForce ").unwrap().1;
        for (os, os_id) in [(Windows::Ten, 57), (Windows::Eleven, 135)] {
            let target = Target::for_model(detected, None, os).unwrap();
            let family = series.iter().find(|s| target.matches_series(s)).unwrap();
            let live = target.resolve(family, &products).unwrap();
            assert_eq!(
                (live.psid, live.pfid, live.os.id()),
                (expected_series, expected_product, os_id),
                "{detected}"
            );
            assert_eq!(live.product, name);
            assert_eq!(Some(live), target.fallback());
        }
    }
}

#[test]
fn notebook_markers_and_compact_variants_preserve_every_sku_token() {
    for (model, pair) in [
        ("  nvidia(R) geforce™  rtx5070ti ", (131, 1068)),
        ("NVIDIA® GeForce RTX4070TiSUPER", (127, 1040)),
        ("RTX 4070 Ti Super", (127, 1040)),
        ("RTX 3080Ti", (120, 964)),
        ("GeForce RTX 5080 Max-Q", (133, 1074)),
        ("NVIDIA GeForce RTX 5080 (Laptop GPU)", (133, 1074)),
        ("RTX5080(Max-Q)", (133, 1074)),
        ("GeForce RTX 5080 Max–Q Laptop GPU", (133, 1074)),
        ("RTX 5070 Ti Laptop GPU (with Max-Q Design)", (133, 1075)),
        ("RTX 4060 (Max − Q Design)", (129, 1007)),
        (
            "NVIDIA GeForce RTX 4060 with NVIDIA Max-Q Design",
            (129, 1007),
        ),
        (
            "NVIDIA GeForce RTX 5080 Laptop GPU with Max-Q Design",
            (133, 1074),
        ),
        ("NVIDIA GeForce RTX 5070Ti Laptop GPU (Max-Q)", (133, 1075)),
        ("RTX 4060 with Max‑Q Design", (129, 1007)),
        ("RTX 3060 Notebook GPU", (123, 940)),
    ] {
        let mapped = Request::for_model(model, Some(1), Windows::Eleven).unwrap();
        assert_eq!((mapped.psid, mapped.pfid), pair, "{model}");
    }
    for bad in [
        "RTX 50 70 Ti",
        "RTX 5070 Titanium",
        "RTX 4070 Super Ti",
        "RTX 4070 Ti SUPER X",
        "RTX 30 80",
        "RTX 3080Ti 12GB",
        "RTX 5080 Laptop GPU Desktop",
        "RTX 5080 Laptop GPUs",
        "RTX 5080 (Laptop GPU",
        "RTX 5080 Max-Q)",
        "RTX 5080 Max-Q Ti",
        "RTX 5070 Ti (SUPER)",
        "RTX 4070 Ti SUPER Max-Q Desktop",
        "RTX 5070 Laptop GPU Laptop GPU",
        "RTX 5060 &pfid=1076",
        "NVIDIA RTX A4000",
        "Intel RTX 4060",
        "AMD Radeon(TM) Graphics",
    ] {
        assert!(
            Target::for_model(bad, Some(1), Windows::Eleven).is_none(),
            "{bad}"
        );
    }
}

#[test]
fn matching_requires_the_whole_sku_unique_id_and_correct_parent() {
    let families = menu(
        Lookup::Series,
        1,
        &[
            (701, "GeForce RTX 40 Series"),
            (702, "GeForce RTX 40 Series (Notebooks)"),
        ],
    );
    let target = Target::for_model("RTX 4070 Ti SUPER", None, Windows::Eleven).unwrap();
    let products = |entries: &[(u16, &str)]| menu(Lookup::Products(701), 701, entries);
    let other = products(&[
        (81, "RTX 4070"),
        (82, "RTX 4070 Ti"),
        (83, "RTX 4070 SUPER"),
    ]);
    assert!(target.resolve(&families[0], &other).is_none());
    let exact = products(&[(84, "NVIDIA GeForce RTX 4070 Ti SUPER")]);
    assert!(target.resolve(&families[1], &exact).is_none());
    let wrong_parent = menu(Lookup::Products(702), 702, &[(84, "RTX 4070 Ti SUPER")]);
    assert!(target.resolve(&families[0], &wrong_parent).is_none());
    let duplicate = products(&[(84, "RTX 4070Ti Super"), (85, "GeForce RTX 4070 Ti SUPER")]);
    assert!(target.resolve(&families[0], &duplicate).is_none());
    let live = target.resolve(&families[0], &exact).unwrap();
    assert_eq!((live.psid, live.pfid), (701, 84));
}

#[test]
fn reject_invalid_empty_or_unrelated_xml() {
    let valid = xml(131, &[(1065, "NVIDIA GeForce RTX 5080")]);
    for bad in [
        String::new(),
        "<html/>".into(),
        "<LookupValueSearch>".into(),
        "<!DOCTYPE html>".to_string() + &valid,
        valid.replace("LookupValueSearch", "WrongRoot"),
        valid.clone() + "<second/>",
        valid.replace("1065", "65536"),
        valid.replace("1065", "0"),
        valid.replace("1065", "1065&amp;osID=57"),
        valid.replace("NVIDIA GeForce RTX 5080", " "),
        xml(127, &[(1065, "NVIDIA GeForce RTX 5080")]),
        xml(131, &[]),
        xml(131, &[(1, "RTX 5070"), (1, "RTX 5070 Ti")]),
        xml(131, &[(1, "RTX 5070"), (2, "rtx 5070")]),
    ] {
        assert!(
            matches!(
                Lookup::Products(131).parse(bad.as_bytes()),
                Err(Failure::InvalidResult)
            ),
            "{bad}"
        );
    }
    assert!(
        Lookup::Series
            .parse(xml(3, &[(131, "GeForce RTX 50 Series")]).as_bytes())
            .is_err()
    );
}
