//! The sample mail with Spaces (`NIMBRA_DEMO=1 NIMBRA_SPACES=1`): each of its five accounts
//! has an inbox of its own, as real accounts do, and new mail arrives in them over time
//! (`ARRIVALS`), so muting, the Spaces' dots, the counts and notifications can be tried.
//! Without `NIMBRA_SPACES` the sample is `inbox()`'s, shared by every account.

use super::*;

/// The sample accounts' ids, as `spaces::sample_spaces` sets them up, and their Spaces:
/// Personal holds the Gmail and iCloud ones, Work two of Northwind's, Side project the last.
pub const GMAIL: &str = "";
pub const ICLOUD: &str = "a1";
pub const WORK: &str = "a2";
pub const HELLO: &str = "a3";
pub const PRESS: &str = "a4";

/// Every sample account: its id and address, in the order Settings lists them.
pub const ACCOUNTS: [(&str, &str); 5] = [
    (GMAIL, "mira.kovac@gmail.com"),
    (ICLOUD, "mira@icloud.com"),
    (WORK, "mira@northwind.studio"),
    (HELLO, "hello@northwind.studio"),
    (PRESS, "press@northwind.studio"),
];

/// The address of a sample account.
pub fn address_of(account: &str) -> &'static str {
    ACCOUNTS
        .iter()
        .find(|(id, _)| *id == account)
        .map_or("", |(_, address)| address)
}

/// What a sample message is: who sent it, what it says, and how it is listed.
struct Message {
    from: (&'static str, &'static str),
    subject: &'static str,
    body: &'static [&'static str],
    unread: bool,
    tag: Option<(&'static str, Accent)>,
    /// A company's mail that passes DMARC, for its picture.
    vouched: bool,
}

impl Message {
    const fn new(
        from: (&'static str, &'static str),
        subject: &'static str,
        body: &'static [&'static str],
    ) -> Self {
        Message {
            from,
            subject,
            body,
            unread: false,
            tag: None,
            vouched: false,
        }
    }

    const fn unread(self) -> Self {
        Message {
            unread: true,
            ..self
        }
    }

    const fn tagged(self, name: &'static str, accent: Accent) -> Self {
        Message {
            tag: Some((name, accent)),
            ..self
        }
    }

    const fn vouched(self) -> Self {
        Message {
            vouched: true,
            ..self
        }
    }

    /// Its row in `account`'s inbox, listed at `time` (a label, as the sample's others
    /// have) under `age`.
    fn row(&self, account: &str, time: &str, age: crate::when::Age) -> Mail {
        let (name, address) = self.from;
        // The first line that is not a greeting, as a listing's snippet is.
        let snippet = self
            .body
            .iter()
            .find(|p| !p.ends_with(','))
            .or(self.body.first())
            .copied()
            .unwrap_or_default();
        let authenticity = if self.vouched {
            mail::Authenticity::Pass
        } else {
            mail::Authenticity::Unknown
        };
        let mut m = Mail {
            row: Row {
                sender: name.into(),
                sender_address: address.into(),
                authenticity,
                subject: self.subject.into(),
                snippet: snippet.into(),
                participants: format!("{name} and you"),
                loaded: true,
                unread: self.unread,
                has_attachments: Some(false),
                has_invite: Some(false),
                account: Some(account.into()),
                header: Header {
                    from: person(name, address),
                    to: vec![person("Mira Kovač", address_of(account))],
                    authenticity,
                    ..Header::default()
                },
                ..Row::default()
            }
            .into(),
            initials: initials(name).into(),
            tone: tone_for(name),
            time: time.to_string().into(),
            age,
            brief: snippet.into(),
            ..Mail::default()
        };
        m.tag = self.tag.map(|(name, accent)| (name.into(), accent));
        m.body = paragraphs(self.body).into();
        m
    }
}

/// The invitation sent to two of Mira's addresses, in two Spaces: a row in each account's
/// inbox, read, cleared and counted on its own, as real mail would be.
const CONFERENCE: Message = Message::new(
    ("Config Europe", "hello@configeurope.example"),
    "You're invited: Config Europe 2027, Amsterdam",
    &[
        "Hi Mira,",
        "You're on the list for Config Europe, 14 to 16 April at the Muziekgebouw in Amsterdam. Reply by 15 January to keep your early seat.",
        "Talks on design systems, calm software and tools for small teams, and a studio day on the 16th.",
        "See you there,\nThe Config Europe team",
    ],
)
.unread()
.tagged("Event", Accent::Sky)
.vouched();

/// Every sample account's inbox, newest first in each, every row naming its account.
pub fn inboxes() -> Vec<Mail> {
    use crate::when::Age::{ThisWeek, Today, Yesterday};
    // (account, message, time, age)
    let rows: [(&str, Message, &str, crate::when::Age); 25] = [
        // Work: mira@northwind.studio, the studio's projects and clients.
        (
            WORK,
            Message::new(
                ("Jonah Reyes", "jonah@northwind.studio"),
                "Q1 roadmap draft",
                &[
                    "Hey Mira,",
                    "First cut of the Q1 roadmap is in the shared folder. I moved the design system audit up and pushed the marketing site to March.",
                    "Can we go through it before Thursday's planning?",
                    "Jonah",
                ],
            )
            .unread(),
            "9:20",
            Today,
        ),
        (
            WORK,
            Message::new(
                ("Ines Duarte", "ines@acme.example"),
                "Brand refresh: feedback on round two",
                &[
                    "Hi Mira,",
                    "The team loved the warmer palette. Two notes: the wordmark feels a little tight at small sizes, and could we see the icon set on a dark background?",
                    "Happy to jump on a call Friday if that is easier.",
                    "Ines",
                ],
            )
            .unread()
            .tagged("Client", Accent::Rose),
            "8:55",
            Today,
        ),
        (WORK, CONFERENCE, "8:10", Today),
        (
            WORK,
            Message::new(
                ("Linear", "notifications@linear.example"),
                "NIM-241 assigned to you",
                &["NIM-241 Onboarding: empty states for every mailbox"],
            )
            .vouched(),
            "7:40",
            Today,
        ),
        (
            WORK,
            Message::new(
                ("Daniel Osei", "daniel@example.com"),
                "Studio lease renewal",
                &[
                    "Hi Mira,",
                    "The landlord sent the renewal for the studio. Same terms, two years, and they will repaint in February.",
                    "I have left comments on clause 7. Ready to sign when you are.",
                ],
            ),
            "Yesterday",
            Yesterday,
        ),
        (
            WORK,
            Message::new(
                ("Figma", "comments@figma.example"),
                "Elena commented on Onboarding v4",
                &["“Can the welcome screen breathe a little more at the top?”"],
            )
            .vouched(),
            "Wednesday",
            ThisWeek,
        ),
        // Work: hello@northwind.studio, enquiries and invoices.
        (
            HELLO,
            Message::new(
                ("Priya Nair", "priya@lumenhealth.example"),
                "New project enquiry: patient app",
                &[
                    "Hello Northwind,",
                    "We are a small clinic group in Rotterdam looking for a studio to redesign our patient app. Budget is set for Q2.",
                    "Would you have time for an intro call next week?",
                    "Priya Nair, Lumen Health",
                ],
            )
            .unread()
            .tagged("Lead", Accent::Violet),
            "9:05",
            Today,
        ),
        (
            HELLO,
            Message::new(
                ("Stripe", "payouts@stripe.example"),
                "Invoice NW-2026-118 paid",
                &["Acme Corp paid invoice NW-2026-118 for €8,400.00. It will be in your next payout."],
            )
            .unread()
            .vouched(),
            "8:30",
            Today,
        ),
        (
            HELLO,
            Message::new(
                ("Tomas Berg", "tomas@fjordcoffee.example"),
                "Question about invoice NW-2026-112",
                &[
                    "Hi,",
                    "Our accounts team asks whether invoice NW-2026-112 can be split between the two shops. Same total, two entities.",
                    "Thanks, Tomas",
                ],
            ),
            "Yesterday",
            Yesterday,
        ),
        (
            HELLO,
            Message::new(
                ("Harbour Bank", "notices@harbourbank.example"),
                "Remittance advice",
                &["A payment of €3,150.00 from Fjord Coffee AB reached the account ending 0932."],
            )
            .vouched(),
            "Wednesday",
            ThisWeek,
        ),
        (
            HELLO,
            Message::new(
                ("Sofia Lindqvist", "sofia@lindqvist.example"),
                "Portfolio review",
                &[
                    "Hi there,",
                    "I am a product designer finishing my degree in Malmö. Would Northwind take a look at my portfolio for the spring internship?",
                    "Sofia",
                ],
            ),
            "Tuesday",
            ThisWeek,
        ),
        // Personal: mira.kovac@gmail.com, family, travel and newsletters.
        (
            GMAIL,
            Message::new(
                ("Ana Kovač", "ana.kovac@gmail.com"),
                "Sunday lunch?",
                &[
                    "Hi sweetheart,",
                    "Dad is making his peka on Sunday. Come at one, and bring Luka if he is back by then.",
                    "Love, Mum",
                ],
            )
            .unread(),
            "9:30",
            Today,
        ),
        (GMAIL, CONFERENCE, "8:10", Today),
        (
            GMAIL,
            Message::new(
                ("KLM", "noreply@klm.example"),
                "Your trip to Lisbon: check in now",
                &["Check-in is open for KL 1691, Amsterdam to Lisbon, on Friday at 7:05. Choose your seat and add your bags."],
            )
            .unread()
            .tagged("Travel", Accent::Sky)
            .vouched(),
            "7:15",
            Today,
        ),
        (
            GMAIL,
            Message::new(
                ("Airbnb", "automated@airbnb.example"),
                "Booking confirmed: Alfama loft",
                &["Your stay in Lisbon is confirmed, Friday to Monday. Check-in from 3 PM; Rui will send the door code the day before."],
            )
            .tagged("Travel", Accent::Sky)
            .vouched(),
            "Yesterday",
            Yesterday,
        ),
        (
            GMAIL,
            Message::new(
                ("The Browser", "newsletter@thebrowser.example"),
                "Five essays worth your weekend",
                &["On slow mornings, the last lighthouse keepers, and why we still write letters."],
            ),
            "Tuesday",
            ThisWeek,
        ),
        // Personal: mira@icloud.com, people close by, receipts.
        (
            ICLOUD,
            Message::new(
                ("Luka Kovač", "luka.k@icloud.com"),
                "Photos from the wedding",
                &[
                    "Hey Mira,",
                    "Finally went through them. 214 photos in the shared album, and the one of Nana dancing is the best thing I have ever taken.",
                    "Luka",
                ],
            )
            .unread(),
            "9:02",
            Today,
        ),
        (
            ICLOUD,
            Message::new(
                ("Dr. Sara Lind", "reception@lindclinic.example"),
                "Appointment reminder: Thursday 10:30",
                &["A reminder of your appointment on Thursday at 10:30. Reply C to confirm or R to choose another time."],
            )
            .unread(),
            "7:50",
            Today,
        ),
        (
            ICLOUD,
            Message::new(
                ("Apple", "no_reply@email.apple.example"),
                "Your receipt from Apple",
                &["iCloud+ with 200 GB, €2.99 a month. Billed to the card ending 1187."],
            )
            .vouched(),
            "Yesterday",
            Yesterday,
        ),
        (
            ICLOUD,
            Message::new(
                ("Spotify", "no-reply@spotify.example"),
                "Your 2026 Wrapped is here",
                &["You listened for 41,212 minutes this year. Your top song will not surprise you."],
            )
            .vouched(),
            "Monday",
            ThisWeek,
        ),
        // Side project: press@northwind.studio, press and interviews.
        (
            PRESS,
            Message::new(
                ("Hannah Weiss", "hannah@pixelweekly.example"),
                "Interview request: calm software",
                &[
                    "Hi Mira,",
                    "I am writing a feature on calm software for Pixel Weekly and would love twenty minutes with you about how Northwind designs for focus.",
                    "Any time next week works for me.",
                    "Hannah",
                ],
            )
            .unread()
            .tagged("Press", Accent::Rose),
            "8:45",
            Today,
        ),
        (
            PRESS,
            Message::new(
                ("Marco Ruiz", "marco@designdetails.example"),
                "Guest spot on Design Details",
                &[
                    "Hey Mira,",
                    "We are recording our winter episodes and would love to have you on. About an hour, remote, and we send questions ahead.",
                    "Marco",
                ],
            )
            .unread(),
            "8:20",
            Today,
        ),
        (
            PRESS,
            Message::new(
                ("Leo Park", "leo@makerlog.example"),
                "Feature in MakerLog: draft for your review",
                &[
                    "Hi Mira,",
                    "Here is the draft of the MakerLog feature. Could you check the quotes and send two photos of the studio by Friday?",
                    "Leo",
                ],
            ),
            "Yesterday",
            Yesterday,
        ),
        (
            PRESS,
            Message::new(
                ("Mention", "alerts@mention.example"),
                "Northwind mentioned in 3 stories",
                &["Northwind Studio was mentioned in Pixel Weekly, Sidebar and The Small Studio newsletter."],
            )
            .vouched(),
            "Tuesday",
            ThisWeek,
        ),
        (
            PRESS,
            Message::new(
                ("Nora Ellis", "nora@smallstudio.example"),
                "Quote for the newsletter?",
                &[
                    "Hi,",
                    "We are rounding up how studios plan their year. Could Mira give us two lines on what Northwind is saying no to in 2027?",
                    "Nora",
                ],
            ),
            "Monday",
            ThisWeek,
        ),
    ];
    rows.iter()
        .map(|(account, message, time, age)| {
            let mut m = message.row(account, time, *age);
            m.timestamp_ms = order_of(time, *age);
            m
        })
        .collect()
}

/// Where a sample row goes among every account's, newest first, as All inboxes merges
/// them: a number below zero (the rows are not dated, and nothing reads a time from it),
/// higher for later ones, so an arrival (dated now) always lists above.
fn order_of(time: &str, age: crate::when::Age) -> i64 {
    use crate::when::Age;
    match age {
        Age::Today => {
            let minutes = time
                .split_once(':')
                .and_then(|(h, m)| Some(h.parse::<i64>().ok()? * 60 + m.parse::<i64>().ok()?))
                .unwrap_or(0);
            minutes - 24 * 60
        }
        Age::Yesterday => -10_000,
        _ => {
            let back = ["Wednesday", "Tuesday", "Monday"]
                .iter()
                .position(|d| *d == time)
                .unwrap_or(3);
            -20_000 - back as i64
        }
    }
}

/// One delivery of the schedule: the same message to one account or more (each gets its
/// own row, as real mail does), after waiting `after` since the one before.
pub struct Arrival {
    pub after: std::time::Duration,
    pub to: &'static [&'static str],
    message: Message,
}

impl Arrival {
    /// Its rows, one for each account it is sent to, arrived at `now_ms`.
    pub fn rows(&self, now_ms: i64) -> Vec<(&'static str, Mail)> {
        let (time, age) = format_time(now_ms);
        self.to
            .iter()
            .map(|account| {
                let mut m = self.message.row(account, &time, age);
                m.timestamp_ms = now_ms;
                m.unread = true;
                (*account, m)
            })
            .collect()
    }
}

const fn arrival(
    after: u64,
    to: &'static [&'static str],
    from: (&'static str, &'static str),
    subject: &'static str,
    body: &'static [&'static str],
) -> Arrival {
    Arrival {
        after: std::time::Duration::from_secs(after),
        to,
        message: Message::new(from, subject, body),
    }
}

/// What arrives, and when: the first after 20 seconds, then every 45 to 90, through every
/// account and Space in turn, one of them sent to two accounts in two Spaces at once. Once
/// through, it starts again from the top. Always the same, so a run can be followed.
pub const ARRIVALS: [Arrival; 10] = [
    arrival(
        20,
        &[WORK],
        ("Jonah Reyes", "jonah@northwind.studio"),
        "Standup moved to 10:15",
        &["Pushing standup by fifteen minutes today, the Acme call ran over."],
    ),
    arrival(
        55,
        &[GMAIL],
        ("Ana Kovač", "ana.kovac@gmail.com"),
        "Bring the photo album?",
        &["If you come on Sunday, bring the album from Split. Nana keeps asking for it."],
    ),
    arrival(
        80,
        &[PRESS],
        ("Hannah Weiss", "hannah@pixelweekly.example"),
        "Re: Interview request: calm software",
        &["Would Tuesday at 11 work? I can send the questions over this afternoon."],
    ),
    arrival(
        45,
        &[HELLO],
        ("Stripe", "payouts@stripe.example"),
        "Payment received from Fjord Coffee",
        &["Fjord Coffee AB paid invoice NW-2026-112 for €3,150.00."],
    ),
    arrival(
        70,
        &[ICLOUD],
        ("Luka Kovač", "luka.k@icloud.com"),
        "Flight lands at 6",
        &["Landing at 6 on Saturday. Any chance of a lift from the airport?"],
    ),
    // To both of Northwind's addresses Elena works with, in Work and in Side project.
    arrival(
        90,
        &[WORK, PRESS],
        ("Elena Brooks", "elena@example.com"),
        "Launch day: final checklist",
        &[
            "Final checklist for Thursday's launch is attached: press embargo lifts at 9, the site goes live at 9:30.",
        ],
    ),
    arrival(
        60,
        &[GMAIL],
        ("KLM", "noreply@klm.example"),
        "Gate change: KL 1691 now boards at D7",
        &["Your flight to Lisbon now boards at gate D7. Boarding starts at 6:25."],
    ),
    arrival(
        50,
        &[HELLO],
        ("Priya Nair", "priya@lumenhealth.example"),
        "Re: New project enquiry: patient app",
        &["Thursday at 2 is perfect. I will bring our product lead too."],
    ),
    arrival(
        85,
        &[PRESS],
        ("Marco Ruiz", "marco@designdetails.example"),
        "Recording link for Thursday",
        &[
            "Here is the link for Thursday's recording. Headphones on, and we will do a quick sound check first.",
        ],
    ),
    arrival(
        65,
        &[WORK],
        ("Linear", "notifications@linear.example"),
        "NIM-252 assigned to you",
        &["NIM-252 Spaces: unread dot on the switcher"],
    ),
];

/// How long before the `n`th arrival (counting from 0, round and round the schedule):
/// as `ARRIVALS` says, or with `fast` (`NIMBRA_DEMO_ARRIVALS=fast`) 3 seconds for the
/// first and 8 for each after.
pub fn wait_before(n: usize, fast: bool) -> std::time::Duration {
    match (fast, n) {
        (true, 0) => std::time::Duration::from_secs(3),
        (true, _) => std::time::Duration::from_secs(8),
        // Once round: the first's 20 seconds were for the app to open.
        (false, n) if n >= ARRIVALS.len() && n % ARRIVALS.len() == 0 => {
            std::time::Duration::from_secs(60)
        }
        (false, n) => ARRIVALS[n % ARRIVALS.len()].after,
    }
}

/// The `n`th arrival, round and round the schedule.
pub fn nth(n: usize) -> &'static Arrival {
    &ARRIVALS[n % ARRIVALS.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_account_has_its_own_inbox_with_unread_in_it() {
        let rows = inboxes();
        for (id, _) in ACCOUNTS {
            let own: Vec<&Mail> = rows
                .iter()
                .filter(|m| m.account.as_deref() == Some(id))
                .collect();
            assert!(own.len() >= 4, "{id}: {}", own.len());
            assert!(own.iter().any(|m| m.unread), "{id}");
            assert!(own.iter().any(|m| !m.unread), "{id}");
            // Sent to that account's address.
            assert!(own.iter().all(|m| m.header.to[0].address == address_of(id)));
        }
        assert!(rows.iter().all(|m| m.account.is_some()));
        // Dated below zero, so arrivals list above them, and later ones above earlier.
        assert!(rows.iter().all(|m| m.timestamp_ms < 0));
        assert!(
            order_of("9:20", crate::when::Age::Today) > order_of("8:55", crate::when::Age::Today)
        );
        assert!(
            order_of("7:40", crate::when::Age::Today)
                > order_of("Yesterday", crate::when::Age::Yesterday)
        );
    }

    #[test]
    fn the_schedule_starts_after_20_seconds_then_waits_45_to_90() {
        assert_eq!(wait_before(0, false).as_secs(), 20);
        for n in 1..ARRIVALS.len() * 2 {
            let wait = wait_before(n, false).as_secs();
            assert!((45..=90).contains(&wait), "{n}: {wait}");
        }
        // Through every account, one arrival to two accounts at once.
        for (id, _) in ACCOUNTS {
            assert!(ARRIVALS.iter().any(|a| a.to.contains(&id)), "{id}");
        }
        assert!(ARRIVALS.iter().any(|a| a.to.len() == 2));
        assert_eq!(wait_before(0, true).as_secs(), 3);
        assert_eq!(wait_before(5, true).as_secs(), 8);
    }

    #[test]
    fn an_arrival_is_a_fresh_unread_row_in_each_account_it_is_sent_to() {
        let two = ARRIVALS.iter().find(|a| a.to.len() == 2).unwrap();
        let now = chrono::Local::now().timestamp_millis();
        let rows = two.rows(now);
        assert_eq!(rows.len(), 2);
        for (account, m) in &rows {
            assert_eq!(m.account.as_deref(), Some(*account));
            assert!(m.unread);
            assert_eq!(m.timestamp_ms, now);
            assert!(!m.time.is_empty());
        }
    }
}
