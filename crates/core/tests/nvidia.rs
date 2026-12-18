use dahagorae_core::drivers::nvidia::{Channel, Failure, Request, Windows};
use serde_json::{Value, json};

fn sample(channel: Channel) -> Value {
    let title = match channel {
        Channel::GameReady => "GeForce%20Game%20Ready%20드라이버",
        Channel::Studio => "NVIDIA%20Studio%20드라이버",
        Channel::Security => "GeForce%20Security%20Update%20Driver",
    };
    json!({
        "Success": "1",
        "Request": [{
            "psid": "120", "pfid": "942", "osID": "57", "languageCode":"1042",
            "theUserRequestedCRD": channel.crd()
        }],
        "IDS": [{"downloadInfo": {
            "Success":"1", "ID":"123456", "Version":"600.72",
            "IsActive":"1", "IsBeta":"0", "IsDC":"1", "Is64Bit":"1",
            "IsCRD": channel.crd(), "Name": title,
            "OSName":"Windows%2011",
            "OSList":[{"OSName":"Windows%2010%2064-bit"},{"OSName":"Windows%2011"}],
            "series":[{"seriesname":"GeForce%20RTX%2030%20Series","products":[
                {"productName":"GeForce%20RTX%203060%20Ti"},
                {"productName":"GeForce%20RTX%203060"}
            ]}],
            "DetailsURL":"https://www.nvidia.com/ko-kr/drivers/details/123456/",
            "DownloadURL":"https://example.invalid/installer.exe",
            "ReleaseNotes":"<b>Ignored HTML</b>"
        }}]
    })
}

fn desktop() -> Request {
    Request::for_model("NVIDIA GeForce RTX 3060", Some(1), Windows::Ten).unwrap()
}

#[test]
fn pascal_accepts_only_a_verified_security_release_for_the_exact_gpu() {
    let security = Channel::Security;
    let req = Request::for_model("GTX 1050 Ti Notebook", None, Windows::Ten).unwrap();
    let mut body = sample(security);
    let bytes = |body: &Value| serde_json::to_vec(body).unwrap();
    assert!(desktop().parse(security, &bytes(&body)).is_err());
    body["Request"][0]["psid"] = json!("102");
    body["Request"][0]["pfid"] = json!("836");
    body["IDS"][0]["downloadInfo"]["series"] = json!([{
        "seriesname":"GeForce%2010%20Series%20%28Notebooks%29",
        "products":[{"productName":"GeForce%20GTX%201050%20Ti"}]
    }]);
    let link = req.parse(security, &bytes(&body)).unwrap();
    assert_eq!(
        serde_json::to_value(link).unwrap()["release"]["channel"],
        "security"
    );
    for (key, invalid) in [
        ("/IDS/0/downloadInfo/Name", "GeForce Game Ready Driver"),
        (
            "/IDS/0/downloadInfo/Name",
            "GeForce Security Update Driver Beta",
        ),
        (
            "/IDS/0/downloadInfo/series/0/seriesname",
            "GeForce 10 Series",
        ),
        (
            "/IDS/0/downloadInfo/series/0/products/0/productName",
            "GeForce GTX 1050",
        ),
        ("/IDS/0/downloadInfo/IsCRD", "1"),
        ("/Request/0/pfid", "825"),
        ("/Request/0/osID", "135"),
        ("/IDS/0/downloadInfo/DetailsURL", "https://example.invalid/"),
    ] {
        let mut bad = body.clone();
        *bad.pointer_mut(key).unwrap() = json!(invalid);
        assert!(req.parse(security, &bytes(&bad)).is_err(), "{key}");
    }
    for channel in [Channel::GameReady, Channel::Studio] {
        let old = sample(channel);
        body["Request"][0]["theUserRequestedCRD"] = json!(channel.crd());
        body["IDS"][0]["downloadInfo"]["IsCRD"] = json!(channel.crd());
        body["IDS"][0]["downloadInfo"]["Name"] = old["IDS"][0]["downloadInfo"]["Name"].clone();
        assert!(req.parse(channel, &bytes(&body)).is_err());
    }
}

#[test]
fn only_verified_public_page_and_version_cross_ipc() {
    for (channel, label) in [
        (Channel::GameReady, "gameReady"),
        (Channel::Studio, "studio"),
    ] {
        let bytes = serde_json::to_vec(&sample(channel)).unwrap();
        let page = desktop().parse(channel, &bytes).unwrap();
        assert_eq!(
            serde_json::to_value(page).unwrap(),
            json!({
                "vendor":"NVIDIA","manual":false,
                "url":"https://www.nvidia.com/ko-kr/drivers/details/123456/",
                "release":{"version":"600.72","channel":label}
            })
        );
    }
}

#[test]
fn require_matching_echo_product_os_family_channel_and_active_package() {
    let channel = Channel::GameReady;
    for (path, bad) in [
        ("/Success", "0"),
        ("/Request/0/psid", "123"),
        ("/Request/0/pfid", "934"),
        ("/Request/0/osID", "135"),
        ("/Request/0/languageCode", "1033"),
        ("/Request/0/theUserRequestedCRD", "1"),
        ("/IDS/0/downloadInfo/Success", "0"),
        ("/IDS/0/downloadInfo/IsCRD", "1"),
        ("/IDS/0/downloadInfo/Name", "NVIDIA Studio Driver"),
        ("/IDS/0/downloadInfo/IsActive", "0"),
        ("/IDS/0/downloadInfo/IsBeta", "1"),
        ("/IDS/0/downloadInfo/IsDC", "0"),
        ("/IDS/0/downloadInfo/Is64Bit", "0"),
        ("/IDS/0/downloadInfo/OSList/0/OSName", "Windows 11"),
        (
            "/IDS/0/downloadInfo/series/0/seriesname",
            "GeForce RTX 30 Series (Notebooks)",
        ),
        (
            "/IDS/0/downloadInfo/series/0/products/1/productName",
            "GeForce RTX 3060 Laptop GPU",
        ),
        ("/IDS/0/downloadInfo/Version", "621.47.exe"),
        ("/IDS/0/downloadInfo/Version", "<script>"),
        ("/IDS/0/downloadInfo/Version", ""),
        ("/IDS/0/downloadInfo/ID", "0"),
        ("/IDS/0/downloadInfo/ID", "+123456"),
        ("/IDS/0/downloadInfo/ID", "0123456"),
        ("/IDS/0/downloadInfo/ID", "../../invalid"),
    ] {
        let mut value = sample(channel);
        *value.pointer_mut(path).unwrap() = bad.into();
        let err = desktop()
            .parse(channel, &serde_json::to_vec(&value).unwrap())
            .unwrap_err();
        assert_eq!(err, Failure::InvalidResult, "{path}");
    }
}

#[test]
fn official_result_labels_can_vary_but_the_full_sku_and_series_must_match() {
    let channel = Channel::GameReady;
    for (model, alias, wrong) in [
        ("RTX 5070 Ti", "GeForce%20RTX5070Ti", "RTX 5070"),
        ("RTX 5070", "GeForce RTX 5070", "RTX 5070 Ti"),
        (
            "RTX 4070 Ti SUPER",
            "GeForce RTX 4070 Ti Super",
            "RTX 4070 Ti",
        ),
        ("RTX 4070 Ti", "RTX4070Ti", "RTX 4070 Ti SUPER"),
        ("RTX 4070 SUPER", "GeForce RTX 4070 SUPER", "RTX 4070"),
        ("RTX 4070", "GeForce RTX 4070", "RTX 4070 SUPER"),
        ("RTX 3080 Ti", "NVIDIA GeForce RTX 3080Ti", "RTX 3080"),
        ("RTX 3080", "NVIDIA GeForce RTX 3080", "RTX 3080 Ti"),
        (
            "RTX 5080 Laptop GPU",
            "GeForce RTX 5080 Laptop GPU",
            "RTX 5080",
        ),
        (
            "RTX 4060 Laptop GPU",
            "NVIDIA GeForce RTX 4060 Laptop GPU",
            "RTX 4060 Ti",
        ),
    ] {
        let request = Request::for_model(model, None, Windows::Ten).unwrap();
        let mut data = sample(channel);
        data["Request"][0]["psid"] = request.psid.to_string().into();
        data["Request"][0]["pfid"] = request.pfid.to_string().into();
        let parse = |series: &str, name: &str| {
            let mut feed = data.clone();
            feed["IDS"][0]["downloadInfo"]["series"] = json!([{
                "seriesname":series, "products":[{"productName":name}]
            }]);
            request.parse(channel, &serde_json::to_vec(&feed).unwrap())
        };
        assert!(parse(request.series, alias).is_ok(), "{model} => {alias}");
        assert!(parse(request.series, wrong).is_err(), "{model} != {wrong}");
        assert!(parse("GeForce RTX 20 Series", alias).is_err(), "{model}");
        assert!(parse(request.series, &format!("{alias} XL")).is_err());
    }
}

#[test]
fn never_use_other_hosts_files_redirects_or_a_different_release() {
    let channel = Channel::Studio;
    for bad in [
        "https://www.nvidia.com/ko-kr/drivers/details/654321/",
        "http://www.nvidia.com/ko-kr/drivers/details/123456/",
        "https://www.nvidia.com/ko-kr/drivers/details/123456/?next=evil",
        "https://www.nvidia.com.example.invalid/ko-kr/drivers/details/123456/",
        "https://www.nvidia.com@evil.invalid/ko-kr/drivers/details/123456/",
        "https://www.nvidia.com/installer.exe",
        "https://kr.download.nvidia.com/driver.exe",
        "file:///c:/installer.exe",
    ] {
        let mut value = sample(channel);
        value["IDS"][0]["downloadInfo"]["DetailsURL"] = bad.into();
        assert!(
            desktop()
                .parse(channel, &serde_json::to_vec(&value).unwrap())
                .is_err()
        );
    }
}

#[test]
fn malformed_partial_or_unexpected_result_counts_require_manual_search() {
    let channel = Channel::GameReady;
    for data in ["", "<html>", "{}", r#"{"Success":"0","IDS":[]}"#] {
        assert!(desktop().parse(channel, data.as_bytes()).is_err());
    }
    for path in [
        "/Request",
        "/IDS",
        "/IDS/0/downloadInfo/series",
        "/IDS/0/downloadInfo/OSList",
    ] {
        let mut value = sample(channel);
        *value.pointer_mut(path).unwrap() = json!([]);
        assert!(
            desktop()
                .parse(channel, &serde_json::to_vec(&value).unwrap())
                .is_err()
        );
    }
    let mut value = sample(channel);
    value["IDS"] = json!([value["IDS"][0], value["IDS"][0]]);
    assert!(
        desktop()
            .parse(channel, &serde_json::to_vec(&value).unwrap())
            .is_err()
    );
}
