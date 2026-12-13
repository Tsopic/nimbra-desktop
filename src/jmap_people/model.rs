use chrono::{LocalResult, NaiveDateTime, TimeZone, Utc};
use serde_json::{Value, json};

pub(super) const LIMIT: usize = 200;

#[derive(Clone)]
pub(super) struct Folder {
    pub id: String,
    pub name: String,
    pub writable: bool,
}

#[derive(Clone)]
pub(super) struct Record {
    pub id: String,
    pub title: String,
    pub detail: String,
    pub value: Value,
}

pub(super) fn text(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

pub(super) fn first_property(value: &Value, collection: &str, property: &str) -> String {
    value
        .get(collection)
        .and_then(Value::as_object)
        .and_then(|items| {
            items
                .values()
                .find_map(|v| v.get(property).and_then(Value::as_str))
        })
        .unwrap_or_default()
        .to_owned()
}

pub(super) fn title(value: &Value, calendar: bool) -> String {
    if calendar {
        return text(value, "title");
    }
    let full = value
        .pointer("/name/full")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if !full.is_empty() {
        return full.to_owned();
    }
    value
        .pointer("/name/components")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|v| v.get("value").and_then(Value::as_str))
        .collect::<Vec<_>>()
        .join(" ")
}

/// A leaf patch preserves structured names, additional addresses and vendor properties.
/// Replacing a collection would discard data this small editor does not expose.
pub(super) fn contact_patch(original: &Value, fields: &[String]) -> Value {
    let mut patch = serde_json::Map::new();
    let old_name = title(original, false);
    if old_name != fields[0] {
        if original.get("name").is_some_and(Value::is_object) {
            patch.insert("name/full".into(), json!(fields[0]));
        } else {
            patch.insert("name".into(), json!({"full": fields[0]}));
        }
    }
    for (collection, property, field) in [("emails", "address", 1), ("phones", "number", 2)] {
        if first_property(original, collection, property) == fields[field] {
            continue;
        }
        let items = original.get(collection).and_then(Value::as_object);
        let first = items.and_then(|items| {
            items
                .iter()
                .find(|(_, v)| v.get(property).and_then(Value::as_str).is_some())
        });
        if let Some((id, _)) = first {
            let id = id.replace('~', "~0").replace('/', "~1");
            let path = if fields[field].is_empty() {
                format!("{collection}/{id}")
            } else {
                format!("{collection}/{id}/{property}")
            };
            patch.insert(
                path,
                if fields[field].is_empty() {
                    Value::Null
                } else {
                    json!(fields[field])
                },
            );
        } else if items.is_some() {
            // Pick an unused key without overwriting an entry with an unknown shape.
            let mut id = "nimbra".to_owned();
            while items.is_some_and(|items| items.contains_key(&id)) {
                id.push('_');
            }
            patch.insert(
                format!("{collection}/{id}"),
                json!({property: fields[field]}),
            );
        } else if !fields[field].is_empty() {
            patch.insert(
                collection.into(),
                json!({"nimbra": {property: fields[field]}}),
            );
        }
    }
    Value::Object(patch)
}

pub(super) fn valid_start(start: &str, zone: &str) -> bool {
    let Ok(start) = NaiveDateTime::parse_from_str(start, "%Y-%m-%dT%H:%M:%S") else {
        return false;
    };
    let Ok(zone) = zone.parse::<chrono_tz::Tz>() else {
        return false;
    };
    matches!(zone.from_local_datetime(&start), LocalResult::Single(_))
}

/// JSCalendar durations use nonnegative weeks/days/hours/minutes/seconds, never months.
pub(super) fn valid_duration(duration: &str) -> bool {
    let Some(rest) = duration.strip_prefix('P') else {
        return false;
    };
    let mut time = false;
    let mut rank = 0;
    let mut digits = String::new();
    let mut positive = false;
    let mut any = false;
    let mut after_t = false;
    for ch in rest.chars() {
        if ch == 'T' && !time && digits.is_empty() {
            time = true;
            after_t = false;
            continue;
        }
        if ch.is_ascii_digit() {
            digits.push(ch);
            continue;
        }
        let next = match (time, ch) {
            (false, 'W') => 1,
            (false, 'D') => 2,
            (true, 'H') => 3,
            (true, 'M') => 4,
            (true, 'S') => 5,
            _ => return false,
        };
        if next <= rank || digits.is_empty() {
            return false;
        }
        if rank == 1 || (next == 1 && rest.contains('T')) {
            return false;
        }
        let Ok(value) = digits.parse::<u32>() else {
            return false;
        };
        positive |= value > 0;
        any = true;
        after_t |= time;
        digits.clear();
        rank = next;
    }
    any && positive && digits.is_empty() && (!time || after_t)
}

pub(super) fn agenda_range() -> (String, String) {
    let now = Utc::now();
    (
        (now - chrono::Duration::days(7)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        (now + chrono::Duration::days(90)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
    )
}

pub(super) fn uid() -> anyhow::Result<String> {
    let mut bytes = [0u8; 16];
    getrandom::getrandom(&mut bytes)
        .map_err(|_| anyhow::anyhow!("random identifier unavailable"))?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_reject_dst_gaps_and_folds_and_invalid_zones() {
        assert!(valid_start("2026-03-29T04:30:00", "Europe/Tallinn"));
        assert!(!valid_start("2026-03-29T03:30:00", "Europe/Tallinn"));
        assert!(!valid_start("2026-10-25T03:30:00", "Europe/Tallinn"));
        assert!(!valid_start("2026-02-30T12:00:00", "UTC"));
        assert!(!valid_start("2026-01-01T12:00:00", "Mars/Olympus"));
    }

    #[test]
    fn contact_edits_only_patch_changed_leaves_and_escape_ids() {
        let card = json!({"name":{"full":"Alice", "components":[{"value":"Alice"}]},
            "emails":{"a/b~c":{"address":"old@example.com", "contexts":{"work":true}}, "other":{"address":"other@example.com"}},
            "x-vendor":"keep"});
        assert_eq!(
            contact_patch(
                &card,
                &["Alice".into(), "new@example.com".into(), "".into()]
            ),
            json!({"emails/a~1b~0c/address":"new@example.com"})
        );
        assert_eq!(
            contact_patch(&card, &["Alice".into(), "".into(), "".into()]),
            json!({"emails/a~1b~0c":null})
        );
    }

    #[test]
    fn duration_has_a_positive_amount_and_ordered_units() {
        for duration in ["PT30M", "P1D", "P2W", "P1DT2H30M", "PT90S"] {
            assert!(valid_duration(duration), "{duration}");
        }
        for duration in [
            "", "P", "PT", "PT0M", "P1M", "PT-1H", "PT1M2H", "P1DT", "P1D2D", "P1W2D", "P1WT1H",
        ] {
            assert!(!valid_duration(duration), "{duration}");
        }
    }
}
