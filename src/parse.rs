use std::net::IpAddr;

use crate::error::Error;

/// Headers the caller copied from the request.
///
/// The crate does not read `X-Forwarded-For`. The connecting IP is
/// `CF-Connecting-IP` only.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Headers<'a> {
    /// `CF-IPCountry`.
    pub country: Option<&'a str>,
    /// `CF-Connecting-IP`.
    pub connecting_ip: Option<&'a str>,
    /// `Accept-Language`.
    pub accept_language: Option<&'a str>,
    /// `User-Agent`.
    pub user_agent: Option<&'a str>,
    /// `X-Screen-Width`, when the page sent it.
    pub screen_width: Option<&'a str>,
    /// `X-Screen-Height`, when the page sent it.
    pub screen_height: Option<&'a str>,
    /// The request host, used only to notice a local development name.
    pub host: Option<&'a str>,
}

/// A coarse device class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Device {
    /// A phone.
    Mobile,
    /// A tablet, including an iPad.
    Tablet,
    /// Anything else, including an empty user agent.
    Desktop,
}

/// A browser name recognized from the user agent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Browser {
    /// Microsoft Edge.
    Edge,
    /// Google Chrome or Chromium.
    Chrome,
    /// Mozilla Firefox.
    Firefox,
    /// Apple Safari.
    Safari,
    /// A user agent this crate does not classify.
    Other,
}

/// Browser and device hints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Client {
    /// Browser family.
    pub browser: Browser,
    /// Major version when the token includes one.
    pub version: Option<String>,
    /// Device class.
    pub device: Device,
}

/// Screen size from the custom width and height headers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Screen {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
}

/// One language from `Accept-Language`, already sorted by quality.
#[derive(Debug, Clone, PartialEq)]
pub struct LanguagePreference {
    /// The tag as sent, such as `en-US`.
    pub tag: String,
    /// Quality from `0.0` through `1.0`. A missing `q` is `1.0`.
    pub quality: f64,
}

/// What the headers say about the visitor.
#[derive(Debug, Clone, PartialEq)]
pub struct Visitor {
    /// Two-letter country, when Cloudflare sent a real country.
    pub country: Option<String>,
    /// Address from `CF-Connecting-IP`, when it parses.
    pub ip: Option<IpAddr>,
    /// Languages in preference order.
    pub languages: Vec<LanguagePreference>,
    /// Browser and device hints.
    pub client: Client,
    /// Screen size, when both dimensions are positive integers.
    pub screen: Option<Screen>,
    /// The host looks local, or Cloudflare did not send a country.
    pub local_development: bool,
}

impl Visitor {
    /// Read a visitor from headers.
    ///
    /// # Examples
    ///
    /// ```
    /// use rumenx_geolocation::Headers;
    ///
    /// let headers = Headers {
    ///     country: Some("bg"),
    ///     connecting_ip: Some("203.0.113.8"),
    ///     ..Headers::default()
    /// };
    /// let visitor = rumenx_geolocation::Visitor::from_headers(headers);
    /// assert_eq!(visitor.country.as_deref(), Some("BG"));
    /// ```
    pub fn from_headers(headers: Headers<'_>) -> Self {
        let country = normalize_country(headers.country);
        let ip = headers.connecting_ip.and_then(|value| value.parse().ok());
        let languages = parse_accept_language(headers.accept_language.unwrap_or(""));
        let client = parse_client(headers.user_agent.unwrap_or(""));
        let screen = parse_screen(headers.screen_width, headers.screen_height);
        let local_development = is_local(ip, headers.host, country.is_none());
        Self {
            country,
            ip,
            languages,
            client,
            screen,
            local_development,
        }
    }

    /// The primary language tag, if the browser sent one.
    pub fn preferred_language(&self) -> Option<&str> {
        self.languages.first().map(|language| language.tag.as_str())
    }
}

/// Languages a site offers for each country.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanguageMap {
    countries: Vec<(String, Vec<String>)>,
}

impl LanguageMap {
    /// Create an empty map.
    pub fn new() -> Self {
        Self {
            countries: Vec::new(),
        }
    }

    /// Record the languages for a country. The code must be two letters.
    pub fn insert(&mut self, country: &str, languages: Vec<String>) -> Result<&mut Self, Error> {
        let country = normalize_country(Some(country))
            .ok_or_else(|| Error::InvalidCountry(country.to_owned()))?;
        if languages.is_empty() || languages.iter().any(|language| language.trim().is_empty()) {
            return Err(Error::Required("language"));
        }
        if let Some(existing) = self.countries.iter_mut().find(|(code, _)| code == &country) {
            existing.1 = languages;
        } else {
            self.countries.push((country, languages));
        }
        Ok(self)
    }

    /// Choose a language for a country.
    ///
    /// The browser tag wins when its primary code is both a country language
    /// and a site language. Otherwise the first country language that the
    /// site offers is used. An unknown country returns nothing.
    pub fn choose(
        &self,
        country: &str,
        browser: &[LanguagePreference],
        site: &[&str],
    ) -> Option<String> {
        let country = normalize_country(Some(country))?;
        let offered = self.countries.iter().find(|(code, _)| code == &country)?;
        if site.is_empty() {
            return offered.1.first().cloned();
        }
        for preference in browser {
            let code = primary_language(&preference.tag);
            if offered.1.iter().any(|language| language == &code)
                && site.iter().any(|language| *language == code)
            {
                return Some(code);
            }
        }
        offered
            .1
            .iter()
            .find(|language| site.iter().any(|site_language| site_language == language))
            .cloned()
    }
}

impl Default for LanguageMap {
    fn default() -> Self {
        Self::new()
    }
}

/// The same choice as [`LanguageMap::choose`], for callers that already hold the map.
pub fn negotiate(
    map: &LanguageMap,
    country: &str,
    browser: &[LanguagePreference],
    site: &[&str],
) -> Option<String> {
    map.choose(country, browser, site)
}

fn normalize_country(value: Option<&str>) -> Option<String> {
    let value = value?.trim();
    if value.len() != 2 || !value.chars().all(|ch| ch.is_ascii_alphabetic()) {
        return None;
    }
    let code = value.to_ascii_uppercase();
    if code == "XX" || code == "T1" {
        None
    } else {
        Some(code)
    }
}

fn parse_accept_language(header: &str) -> Vec<LanguagePreference> {
    let mut languages = Vec::new();
    for part in header.split(',') {
        let mut pieces = part.split(';');
        let tag = pieces.next().unwrap_or("").trim();
        if tag.is_empty() || tag == "*" {
            continue;
        }
        let mut quality = 1.0;
        for piece in pieces {
            let piece = piece.trim();
            if let Some(value) = piece.strip_prefix("q=") {
                if let Ok(parsed) = value.parse::<f64>() {
                    if (0.0..=1.0).contains(&parsed) {
                        quality = parsed;
                    }
                }
            }
        }
        languages.push(LanguagePreference {
            tag: tag.to_owned(),
            quality,
        });
    }
    languages.sort_by(|left, right| {
        right
            .quality
            .partial_cmp(&left.quality)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    languages
}

fn primary_language(tag: &str) -> String {
    tag.split(['-', '_'])
        .next()
        .unwrap_or(tag)
        .trim()
        .to_ascii_lowercase()
}

fn parse_client(user_agent: &str) -> Client {
    let lower = user_agent.to_ascii_lowercase();
    let device = if lower.contains("ipad") || lower.contains("tablet") {
        Device::Tablet
    } else if lower.contains("mobile") || lower.contains("iphone") || lower.contains("android") {
        Device::Mobile
    } else {
        Device::Desktop
    };
    let (browser, token) = if lower.contains("edg/") {
        (Browser::Edge, "edg/")
    } else if lower.contains("chrome/") || lower.contains("chromium/") {
        (
            Browser::Chrome,
            if lower.contains("chrome/") {
                "chrome/"
            } else {
                "chromium/"
            },
        )
    } else if lower.contains("firefox/") {
        (Browser::Firefox, "firefox/")
    } else if lower.contains("safari/") {
        (Browser::Safari, "version/")
    } else {
        (Browser::Other, "")
    };
    Client {
        browser,
        version: version_after(user_agent, token),
        device,
    }
}

fn version_after(user_agent: &str, token: &str) -> Option<String> {
    if token.is_empty() {
        return None;
    }
    let lower = user_agent.to_ascii_lowercase();
    let start = lower.find(token)? + token.len();
    let version: String = user_agent[start..]
        .chars()
        .take_while(|ch| ch.is_ascii_digit() || *ch == '.')
        .collect();
    if version.is_empty() {
        None
    } else {
        Some(version)
    }
}

fn parse_screen(width: Option<&str>, height: Option<&str>) -> Option<Screen> {
    let width = width?.trim().parse::<u32>().ok()?;
    let height = height?.trim().parse::<u32>().ok()?;
    if width == 0 || height == 0 {
        None
    } else {
        Some(Screen { width, height })
    }
}

fn is_local(ip: Option<IpAddr>, host: Option<&str>, country_missing: bool) -> bool {
    if country_missing {
        return true;
    }
    if let Some(host) = host {
        let host = host.to_ascii_lowercase();
        if host.contains("localhost") || host.contains(".local") {
            return true;
        }
    }
    match ip {
        Some(IpAddr::V4(address)) => address.is_loopback() || address.is_private(),
        Some(IpAddr::V6(address)) => address.is_loopback(),
        None => true,
    }
}
