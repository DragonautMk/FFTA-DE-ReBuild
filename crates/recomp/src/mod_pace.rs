//! Keeps the questions to each site that publishes mods below its limits. Sites count requests by
//! the hour and by address, and each has its own rules, so each site has its own count here.
use crate::mod_links::{self, Net};
use serde::{Deserialize, Serialize};
use std::path::Path;

const HOUR: u64 = 60 * 60;
const LONGEST_WAIT: u64 = 24 * HOUR;

/// Requests in one hour that this program allows itself. These are our own careful numbers, not
/// the limits of the sites, which change and often depend on what else the player does there.
fn allowance(site: &str) -> u32 {
    match site {
        "github.com" | "gitlab.com" => 30,
        "bitbucket.org" | "codeberg.org" => 20,
        // An author who tries a mod from their own computer.
        _ if mod_links::is_local(&format!("http://{site}")) => 1000,
        // A small server of someone.
        _ => 15,
    }
}

/// The headers of the last answer: the earlier ones are redirections.
pub fn last_answer(headers: &str) -> &str {
    // At the start of a line, because a server can have HTTP/ in its name.
    let at = headers.rfind("\nHTTP/").map_or(0, |at| at + 1);
    &headers[at..]
}

/// Why a request brought nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Failure {
    pub message: String,
    /// Seconds before its site may be asked again.
    pub wait: Option<u64>,
    /// The site gave an answer, so it can be reached.
    pub answered: bool,
}
impl Failure {
    /// From the headers of a refused request.
    pub fn from_answer(message: String, headers: &str, now: u64) -> Self {
        let last = last_answer(headers);
        let status = last.split_whitespace().nth(1).and_then(|code| code.parse::<u16>().ok());
        let number = |name: &str| {
            let field = |line: &str| line.split_once(':').filter(|(key, _)| key.trim().eq_ignore_ascii_case(name)).and_then(|(_, value)| value.trim().parse::<u64>().ok());
            last.lines().find_map(field)
        };
        let after = number("retry-after");
        let used_up = ["x-ratelimit-remaining", "ratelimit-remaining"].into_iter().any(|name| number(name) == Some(0));
        let limited = match status {
            Some(429) => true,
            Some(403 | 503) => after.is_some() || used_up,
            _ => false,
        };
        // Some sites give the time of the next hour instead, others the seconds until then.
        let reset = ["x-ratelimit-reset", "ratelimit-reset"].into_iter().find_map(number);
        let reset = reset.map(|reset| if reset > LONGEST_WAIT * 365 { reset.saturating_sub(now) } else { reset });
        let wait = limited.then(|| after.or(reset).unwrap_or(HOUR).clamp(60, LONGEST_WAIT));
        Self { message, wait, answered: status.is_some_and(|status| status >= 400) }
    }
    pub fn within(self, change: impl FnOnce(String) -> String) -> Self {
        // A refusal for now says nothing about the link.
        if self.wait.is_some() { self } else { Self { message: change(self.message), ..self } }
    }
}
impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}
impl From<String> for Failure {
    fn from(message: String) -> Self {
        Self { message, ..Default::default() }
    }
}
impl From<&str> for Failure {
    fn from(message: &str) -> Self {
        message.to_string().into()
    }
}
impl From<Failure> for String {
    fn from(failure: Failure) -> Self {
        failure.message
    }
}

/// What one site was asked lately. Times are seconds since 1970.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Host {
    /// Start of the hour that is counted.
    #[serde(default)]
    since: u64,
    #[serde(default)]
    requests: u32,
    /// The site itself asked to wait until then.
    #[serde(default)]
    wait_until: u64,
}
impl Host {
    /// Seconds to wait before another request, if any. The automatic check only uses half of the
    /// hour, so that the player can still add a mod.
    pub fn wait(&self, site: &str, automatic: bool, now: u64) -> Option<u64> {
        // A clock that was set back must not block a site for long.
        let asked = self.wait_until.checked_sub(now).filter(|wait| (1..=LONGEST_WAIT).contains(wait));
        let limit = allowance(site) / if automatic { 2 } else { 1 };
        let full = (now.abs_diff(self.since) < HOUR && self.requests >= limit).then(|| (self.since + HOUR).saturating_sub(now).clamp(1, HOUR));
        asked.max(full)
    }
    pub fn matters(&self, now: u64) -> bool {
        now.abs_diff(self.since) < HOUR || self.wait_until > now
    }
    fn count(&mut self, now: u64) {
        if now.abs_diff(self.since) >= HOUR {
            (self.since, self.requests) = (now, 0);
        }
        self.requests += 1;
    }
}

/// The network, with every request counted for its site and refused here when it had enough.
pub struct Paced<'a> {
    pub net: &'a dyn Net,
    pub folder: &'a Path,
    pub automatic: bool,
}
impl Paced<'_> {
    fn ask<T>(&self, url: &str, request: impl FnOnce() -> Result<T, Failure>) -> Result<T, Failure> {
        let site = mod_links::site(url);
        let wait = mod_links::edit_host(self.folder, &site, |host| {
            let wait = host.wait(&site, self.automatic, mod_links::now());
            if wait.is_none() {
                host.count(mod_links::now());
            }
            wait
        })?;
        let later = |wait: u64| Failure {
            message: format!("{site} was asked enough for now; try again in {} minute(s)", wait.div_ceil(60)),
            wait: Some(wait),
            answered: true,
        };
        if let Some(wait) = wait {
            return Err(later(wait));
        }
        request().map_err(|failure| match failure.wait {
            Some(wait) => {
                let _ = mod_links::edit_host(self.folder, &site, |host| host.wait_until = mod_links::now() + wait);
                later(wait)
            }
            None => failure,
        })
    }
}
impl Net for Paced<'_> {
    fn get(&self, url: &str, limit: u64) -> Result<Vec<u8>, Failure> {
        self.ask(url, || self.net.get(url, limit))
    }
    fn head(&self, url: &str) -> Result<String, Failure> {
        self.ask(url, || self.net.head(url))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sites_tell_how_long_to_wait() {
        let wait = |headers: &str| Failure::from_answer(String::new(), headers, 2_000_000_000).wait;
        assert_eq!(wait("HTTP/2 429\r\nRetry-After: 90\r\n"), Some(90));
        assert_eq!(wait("HTTP/2 429\r\n"), Some(HOUR));
        assert_eq!(wait("HTTP/1.0 429 Too Many Requests\r\nServer: BaseHTTP/0.6\r\nRetry-After: 90\r\n"), Some(90));
        assert_eq!(wait("HTTP/2 429\r\nretry-after: Wed, 21 Oct 2026 07:28:00 GMT\r\nratelimit-reset: 300\r\n"), Some(300));
        assert_eq!(wait("HTTP/2 403\r\nx-ratelimit-remaining: 0\r\nx-ratelimit-reset: 2000000600\r\n"), Some(600));
        assert_eq!(wait("HTTP/2 429\r\nretry-after: 99999999\r\n"), Some(LONGEST_WAIT));
        assert_eq!((wait("HTTP/2 403\r\n"), wait("HTTP/2 404\r\nretry-after: 9\r\n"), wait("")), (None, None, None));
        assert_eq!(wait("HTTP/2 302\r\nretry-after: 9\r\n\r\nHTTP/2 404\r\n"), None);
        let failure = |headers| Failure::from_answer(String::new(), headers, 0).answered;
        assert!(failure("HTTP/2 404\r\n") && !failure(""));
    }

    #[test]
    fn each_hour_has_its_own_count() {
        let mut host = Host::default();
        let now = 2_000_000_000;
        for _ in 0..10 {
            host.count(now);
        }
        assert_eq!((host.wait("codeberg.org", true, now + 600), host.wait("codeberg.org", false, now + 600)), (Some(3000), None));
        assert_eq!(host.wait("github.com", true, now + 600), None);
        assert_eq!(host.wait("codeberg.org", true, now + HOUR), None);
        host.count(now + HOUR);
        assert_eq!(host.requests, 1);
        host.wait_until = now + HOUR + 50;
        assert_eq!(host.wait("codeberg.org", false, now + HOUR), Some(50));
        assert!(host.matters(now + HOUR) && !host.matters(now + 3 * HOUR));
    }
}
