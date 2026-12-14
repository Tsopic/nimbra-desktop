//! History downloads and local retention have independent defaults and overrides.
//! The default option on an account follows later changes in Privacy & Security.

use super::*;
use crate::settings::Settings;
use nimbra_core::mailstore::{CacheBudget, SyncLimit, Window};
use std::collections::BTreeMap;

struct Choice<T> {
    options: Vec<(Option<T>, SharedString)>,
    selected: usize,
}

impl<T: Copy + Eq> Choice<T> {
    fn new(
        values: impl IntoIterator<Item = T>,
        label: impl Fn(T) -> SharedString,
        default: T,
        overrides: &BTreeMap<String, T>,
        account: Option<&str>,
    ) -> Self {
        let current = account.map_or(Some(default), |id| overrides.get(id).copied());
        let mut options = Vec::new();
        if account.is_some() {
            let inherited = label(default);
            options.push((
                None,
                t!("settings-history-default", value = inherited.as_ref()),
            ));
        }
        options.extend(values.into_iter().map(|value| (Some(value), label(value))));
        let selected = options.iter().position(|(v, _)| *v == current).unwrap_or(0);
        Self { options, selected }
    }
}

fn save<T>(
    account: Option<&str>,
    choice: Option<T>,
    default: &mut T,
    overrides: &mut BTreeMap<String, T>,
) {
    match (account, choice) {
        (None, Some(value)) => *default = value,
        (Some(id), Some(value)) => {
            overrides.insert(id.into(), value);
        }
        (Some(id), None) => {
            overrides.remove(id);
        }
        (None, None) => {}
    }
}

impl SettingsWindow {
    pub(super) fn history_rows(
        &self,
        t: &Theme,
        account: Option<&str>,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let owner = self.owner.read(cx);
        let s = &owner.settings;
        let sync = Choice::new(
            SyncLimit::ALL,
            |limit| match limit.conversations() {
                Some(0) => t!("settings-sync-demand"),
                Some(n) => crate::i18n::number(n).into(),
                None => t!("settings-sync-unlimited"),
            },
            s.background_sync,
            &s.account_sync,
            account,
        );
        let keep = Choice::new(
            Window::ALL,
            |window| match window {
                Window::OneDay => t!("settings-keep-days", n = 1),
                Window::SevenDays => t!("settings-keep-days", n = 7),
                Window::ThirtyDays => t!("settings-keep-days", n = 30),
                Window::ThreeMonths => t!("settings-keep-months", n = 3),
                Window::SixMonths => t!("settings-keep-months", n = 6),
                Window::OneYear => t!("settings-keep-years", n = 1),
                Window::TwoYears => t!("settings-keep-years", n = 2),
                Window::FiveYears => t!("settings-keep-years", n = 5),
                Window::Everything => t!("settings-keep-everything"),
            },
            s.keep_mail,
            &s.account_keep_mail,
            account,
        );
        let budget = Choice::new(
            CacheBudget::ALL,
            |limit| match limit.bytes() {
                Some(bytes) => crate::storage::size(bytes).into(),
                None => t!("settings-cache-unlimited"),
            },
            s.cache_budget,
            &s.account_budget,
            account,
        );
        let hint = account
            .and_then(|id| owner.kept_hint(id))
            .unwrap_or_default();
        vec![
            self.history_row(
                t,
                "background-sync",
                &t!("settings-sync-limit"),
                &hint,
                account,
                sync,
                cx,
                |s, id, v| save(id, v, &mut s.background_sync, &mut s.account_sync),
            ),
            self.history_row(
                t,
                "keep-mail",
                &t!("settings-keep-mail"),
                "",
                account,
                keep,
                cx,
                |s, id, v| save(id, v, &mut s.keep_mail, &mut s.account_keep_mail),
            ),
            self.history_row(
                t,
                "cache-budget",
                &if account.is_some() {
                    t!("settings-local-limit")
                } else {
                    t!("settings-cache-budget")
                },
                "",
                account,
                budget,
                cx,
                |s, id, v| save(id, v, &mut s.cache_budget, &mut s.account_budget),
            ),
        ]
    }

    #[allow(clippy::too_many_arguments)]
    fn history_row<T: Copy + 'static>(
        &self,
        t: &Theme,
        id: &'static str,
        label: &str,
        detail: &str,
        account: Option<&str>,
        choice: Choice<T>,
        cx: &mut Context<Self>,
        apply: fn(&mut Settings, Option<&str>, Option<T>),
    ) -> AnyElement {
        let account_id = account.map(str::to_owned);
        let (values, labels): (Vec<_>, Vec<_>) = choice.options.into_iter().unzip();
        let options: Vec<&str> = labels.iter().map(|s| s.as_ref()).collect();
        let pick = move |this: &mut Self, i: usize, cx: &mut Context<Self>| {
            this.owner.update(cx, |n, cx| {
                let account = account_id.as_deref();
                if account.is_some_and(|id| !n.settings.accounts.iter().any(|a| a.id == id)) {
                    return;
                }
                n.change_history(cx, |s| apply(s, account, values[i]));
            });
        };
        if account.is_some() || options.len() > 5 {
            row(
                t,
                label,
                detail,
                self.choice_list(t, id, &options, choice.selected, cx, pick),
            )
        } else {
            stacked_row(
                t,
                label,
                detail,
                self.choice_with(t, id, "", &options, choice.selected, cx, pick),
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Choice, Settings, SyncLimit, save};

    #[test]
    fn inheriting_and_pinning_the_same_value_are_different_choices() {
        let mut s = Settings::default();
        let options = |s: &Settings, id| {
            Choice::new(
                SyncLimit::ALL,
                |_| "value".into(),
                s.background_sync,
                &s.account_sync,
                id,
            )
        };
        let global = options(&s, None);
        let local = options(&s, Some("busy"));
        assert_eq!(global.options[global.selected].0, Some(SyncLimit::OnDemand));
        assert_eq!(local.options[local.selected].0, None);
        save(
            Some("busy"),
            local.options[1].0,
            &mut s.background_sync,
            &mut s.account_sync,
        );
        save(
            None,
            Some(SyncLimit::Recent500),
            &mut s.background_sync,
            &mut s.account_sync,
        );
        assert_eq!(s.sync_for("quiet"), SyncLimit::Recent500);
        assert_eq!(s.sync_for("busy"), SyncLimit::OnDemand);
        save(
            Some("busy"),
            local.options[0].0,
            &mut s.background_sync,
            &mut s.account_sync,
        );
        assert_eq!(s.sync_for("busy"), SyncLimit::Recent500);
    }
}
