use std::net::Ipv4Addr;

use crate::{Browser, Device, Error, Headers, LanguageMap, Visitor, negotiate};

#[test]
fn reads_a_cloudflare_visitor() {
    let visitor = Visitor::from_headers(Headers {
        country: Some(" bg "),
        connecting_ip: Some("203.0.113.8"),
        accept_language: Some("fr-CA;q=0.5, en-US, *;q=0.1, bad;q=no, de;q=1.5, en;q=0.9"),
        user_agent: Some("Mozilla/5.0 Chrome/122.0.0.0 Mobile"),
        screen_width: Some("390"),
        screen_height: Some("844"),
        host: Some("example.com"),
    });
    assert_eq!(visitor.country.as_deref(), Some("BG"));
    assert_eq!(visitor.ip, Some(Ipv4Addr::new(203, 0, 113, 8).into()));
    assert_eq!(visitor.preferred_language(), Some("en-US"));
    assert_eq!(visitor.languages[1].tag, "bad");
    assert_eq!(visitor.languages[3].tag, "en");
    assert_eq!(visitor.languages[4].tag, "fr-CA");
    assert_eq!(visitor.client.browser, Browser::Chrome);
    assert_eq!(visitor.client.version.as_deref(), Some("122.0.0.0"));
    assert_eq!(visitor.client.device, Device::Mobile);
    assert_eq!(visitor.screen.unwrap().width, 390);
    assert!(!visitor.local_development);
}

#[test]
fn classifies_browsers_and_devices() {
    let cases = [
        ("Edg/120.0", Browser::Edge, Some("120.0"), Device::Desktop),
        (
            "Chromium/119.0",
            Browser::Chrome,
            Some("119.0"),
            Device::Desktop,
        ),
        (
            "Firefox/121.0 iPad",
            Browser::Firefox,
            Some("121.0"),
            Device::Tablet,
        ),
        (
            "Version/17.0 Safari/605 Tablet",
            Browser::Safari,
            Some("17.0"),
            Device::Tablet,
        ),
        ("curl/8.0", Browser::Other, None, Device::Desktop),
        ("Chrome/ Android", Browser::Chrome, None, Device::Mobile),
        ("iPhone", Browser::Other, None, Device::Mobile),
    ];
    for (agent, browser, version, device) in cases {
        let visitor = Visitor::from_headers(Headers {
            country: Some("US"),
            connecting_ip: Some("203.0.113.9"),
            user_agent: Some(agent),
            host: Some("example.com"),
            ..Headers::default()
        });
        assert_eq!(visitor.client.browser, browser, "{agent}");
        assert_eq!(visitor.client.version.as_deref(), version, "{agent}");
        assert_eq!(visitor.client.device, device, "{agent}");
    }
}

#[test]
fn treats_special_and_local_values_as_development() {
    let missing = Visitor::from_headers(Headers::default());
    assert!(missing.country.is_none());
    assert!(missing.ip.is_none());
    assert!(missing.languages.is_empty());
    assert!(missing.preferred_language().is_none());
    assert!(missing.local_development);
    assert!(missing.screen.is_none());

    let unknown = Visitor::from_headers(Headers {
        country: Some("XX"),
        connecting_ip: Some("not-an-ip"),
        screen_width: Some("0"),
        screen_height: Some("10"),
        host: Some("app.localhost"),
        ..Headers::default()
    });
    assert!(unknown.country.is_none());
    assert!(unknown.local_development);

    let tor = Visitor::from_headers(Headers {
        country: Some("T1"),
        connecting_ip: Some("::1"),
        screen_width: Some("x"),
        screen_height: Some("10"),
        host: Some("shop.local"),
        ..Headers::default()
    });
    assert!(tor.country.is_none());
    assert!(tor.ip.is_some());
    assert!(tor.local_development);

    let private_net = Visitor::from_headers(Headers {
        country: Some("DE"),
        connecting_ip: Some("192.168.1.4"),
        host: Some("example.com"),
        ..Headers::default()
    });
    assert!(private_net.local_development);
    let ten = Visitor::from_headers(Headers {
        country: Some("DE"),
        connecting_ip: Some("10.1.1.1"),
        host: Some("example.com"),
        ..Headers::default()
    });
    assert!(ten.local_development);
    let carrier = Visitor::from_headers(Headers {
        country: Some("DE"),
        connecting_ip: Some("172.16.0.4"),
        ..Headers::default()
    });
    assert!(carrier.local_development);
    let named = Visitor::from_headers(Headers {
        country: Some("DE"),
        connecting_ip: Some("203.0.113.8"),
        host: Some("App.LocalHost"),
        ..Headers::default()
    });
    assert!(named.local_development);
    let dotted = Visitor::from_headers(Headers {
        country: Some("DE"),
        connecting_ip: Some("203.0.113.8"),
        host: Some("printer.local"),
        ..Headers::default()
    });
    assert!(dotted.local_development);
    let public_v6 = Visitor::from_headers(Headers {
        country: Some("DE"),
        connecting_ip: Some("2001:db8::1"),
        host: Some("example.com"),
        ..Headers::default()
    });
    assert!(!public_v6.local_development);
    let loopback_v6 = Visitor::from_headers(Headers {
        country: Some("DE"),
        connecting_ip: Some("::1"),
        host: Some("example.com"),
        ..Headers::default()
    });
    assert!(loopback_v6.local_development);
    let no_ip = Visitor::from_headers(Headers {
        country: Some("DE"),
        host: Some("example.com"),
        ..Headers::default()
    });
    assert!(no_ip.ip.is_none());
    assert!(no_ip.local_development);
}

#[test]
fn negotiates_a_site_language() {
    let mut map = LanguageMap::default();
    assert_eq!(
        map.insert("bg", vec![" ".into()]),
        Err(Error::Required("language"))
    );
    assert_eq!(
        map.insert("nope", vec!["en".into()]),
        Err(Error::InvalidCountry("nope".into()))
    );
    map.insert("ca", vec!["en".into(), "fr".into()]).unwrap();
    map.insert("CA", vec!["fr".into(), "en".into()]).unwrap();
    let browser = Visitor::from_headers(Headers {
        accept_language: Some("en-CA, de;q=0.2"),
        ..Headers::default()
    })
    .languages;
    assert_eq!(
        negotiate(&map, "ca", &browser, &["fr", "en"]).as_deref(),
        Some("en")
    );
    assert_eq!(map.choose("ca", &[], &["en"]).as_deref(), Some("en"));
    assert_eq!(map.choose("ca", &[], &[]).as_deref(), Some("fr"));
    assert_eq!(map.choose("us", &browser, &["en"]), None);
    assert_eq!(map.choose(" ", &browser, &["en"]), None);
    assert!(
        Error::InvalidCountry("bg".into())
            .to_string()
            .contains("bg")
    );
}

#[test]
fn equal_quality_keeps_a_stable_order() {
    let languages = Visitor::from_headers(Headers {
        accept_language: Some("de;q=nan, en;q=0.5, fr;q=0.5"),
        ..Headers::default()
    })
    .languages;
    assert_eq!(languages[0].tag, "de");
    assert_eq!(languages[1].tag, "en");
    assert_eq!(languages[2].tag, "fr");
    assert!((languages[1].quality - 0.5).abs() < f64::EPSILON);
}
