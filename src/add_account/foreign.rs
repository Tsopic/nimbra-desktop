//! JMAP servers the address's own organization does not vouch for. An address's JMAP server
//! can be named by a DNS record alone, or by a redirect, and anyone on the network can
//! answer for DNS, with a server of theirs whose certificate is good for its own name. Such
//! a server is shown by name (`jmap::Discovered::foreign`, `jmap::foreign_host`), and gets
//! no password before the user agreed to it.

use super::{CertificateFix, Problem};

/// The server a sign-in must stop at: `foreign` (the host of another organization the
/// session is at, if it is), unless it is the one `agreed` to.
pub(super) fn unagreed_host(foreign: Option<String>, agreed: Option<&str>) -> Option<String> {
    foreign.filter(|host| agreed != Some(host.as_str()))
}

/// What the form says of such a server, with the button to agree to it.
pub(super) fn problem(email: &str, host: String) -> Problem {
    let fix = CertificateFix::UseForeignJmap {
        host,
        asked: domain_of(email),
    };
    Problem {
        text: fix.explain("incoming"),
        app_password: None,
        fix: Some(fix),
    }
}

fn domain_of(email: &str) -> String {
    email
        .trim()
        .rsplit_once('@')
        .map_or("", |(_, domain)| domain)
        .trim_end_matches('.')
        .to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jmap::foreign_host;

    #[test]
    fn a_server_of_another_organization_has_to_be_agreed_to_by_name() {
        let own = [
            ("ana@example.com", "https://example.com/.well-known/jmap"),
            (
                "ana@example.com",
                "https://jmap.example.com:8443/.well-known/jmap",
            ),
            (
                "Ana@Staff.Example.com",
                "https://jmap.example.com/.well-known/jmap",
            ),
            ("ana@office.lan", "https://mail.office.lan/.well-known/jmap"),
            ("ana@example.com", "https://api.fastmail.com/jmap/session"),
        ];
        for (email, url) in own {
            assert_eq!(foreign_host(url, email), None, "{email} {url}");
        }
        let foreign = [
            ("ana@example.com", "jmap.mallory.com"),
            ("ana@example.com", "example.com.mallory.com"),
            ("ana@example.com", "notexample.com"),
            ("ana@example.co.uk", "mallory.co.uk"),
            ("ana@office.lan", "mail.other.lan"),
            ("ana@example.com", "jmap.mallory.com:8443"),
        ];
        for (email, host) in foreign {
            let found = || foreign_host(&format!("https://{host}/.well-known/jmap"), email);
            assert_eq!(found().as_deref(), Some(host));
            assert_eq!(unagreed_host(found(), None).as_deref(), Some(host));
            assert_eq!(unagreed_host(found(), Some(host)), None);
            assert_eq!(
                unagreed_host(found(), Some("jmap.agreed.com")).as_deref(),
                Some(host),
                "agreeing to one server is not agreeing to the next"
            );
        }
    }

    #[test]
    fn a_provider_with_known_servers_is_not_looked_up() {
        for email in ["ana@yahoo.com", "ana@icloud.com", "ana@gmx.net"] {
            assert!(crate::jmap::discover(email).unwrap().is_none(), "{email}");
        }
        let fastmail = crate::jmap::discover("ana@fastmail.com").unwrap().unwrap();
        assert!(fastmail.fastmail);
        assert_eq!(fastmail.foreign, None);
    }
}
