//! An account's OpenPGP key beside its S/MIME certificate: which standard new mail uses,
//! what it asks for, and what goes with the key (in GPUI's test app, as `app_tests`).

use super::app_tests::launched_with;
use crate::smime::{Protection, Scheme};
use nimbra_core::testing::Fake;

fn sample_key() -> crate::openpgp::KeyInfo {
    crate::data::sample_openpgp().0
}

#[test]
fn an_account_with_only_an_openpgp_key_writes_with_openpgp() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[fake]);
    let id = ids[0].clone();
    nimbra.update(cx, |nimbra, cx| {
        // No key, no certificate: nothing changes.
        assert_eq!(nimbra.scheme_for(&id), None);
        assert_eq!(nimbra.new_protection(&id), Protection::default());

        nimbra.openpgp_key_set(id.clone(), sample_key(), cx);
        assert_eq!(nimbra.scheme_for(&id), Some(Scheme::OpenPgp));
        // Nothing asked by default, but in OpenPGP, so the composer's switches use it.
        let fresh = nimbra.new_protection(&id);
        assert!(!fresh.any());
        assert_eq!(fresh.scheme, Scheme::OpenPgp);

        let sign = Protection {
            sign: true,
            encrypt: false,
            scheme: Scheme::OpenPgp,
        };
        nimbra.settings.set_openpgp_of(&id, sign);
        assert_eq!(nimbra.new_protection(&id), sign);

        nimbra.remove_openpgp_key(&id, cx);
        assert!(nimbra.openpgp_key_of(&id).is_none());
        assert_eq!(nimbra.new_protection(&id), Protection::default());
        // A key imported again starts with nothing asked for.
        assert!(!nimbra.settings.openpgp_of(&id).any());
    });
}

#[test]
fn with_both_the_picked_standard_takes_the_defaults_with_it() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[fake]);
    let id = ids[0].clone();
    nimbra.update(cx, |nimbra, cx| {
        nimbra.certificate_imported(id.clone(), crate::data::sample_certificate(), cx);
        let both = Protection {
            sign: true,
            encrypt: true,
            scheme: Scheme::Smime,
        };
        nimbra.settings.set_smime_of(&id, both);
        nimbra.openpgp_key_set(id.clone(), sample_key(), cx);
        // S/MIME was there first and asks for something: it stays.
        assert_eq!(nimbra.scheme_for(&id), Some(Scheme::Smime));
        assert_eq!(nimbra.new_protection(&id), both);

        nimbra.pick_scheme(&id, Scheme::OpenPgp, cx);
        assert_eq!(nimbra.scheme_for(&id), Some(Scheme::OpenPgp));
        let moved = nimbra.new_protection(&id);
        assert!(moved.sign && moved.encrypt);
        assert_eq!(moved.scheme, Scheme::OpenPgp);
        assert!(!nimbra.settings.smime_of(&id).any());
        // The engine agrees on what new mail asks for.
        assert_eq!(nimbra.settings.protection_of(&id), moved);

        // Picked with nothing asked for, it still holds.
        nimbra.settings.set_openpgp_of(&id, Protection::default());
        assert_eq!(nimbra.scheme_for(&id), Some(Scheme::OpenPgp));
        nimbra.pick_scheme(&id, Scheme::Smime, cx);
        assert_eq!(nimbra.scheme_for(&id), Some(Scheme::Smime));
        // Kept in Settings, so it holds at the next launch.
        assert_eq!(nimbra.settings.scheme_of(&id), Some(Scheme::Smime));
        // Even when the other one's defaults ask for something.
        nimbra.settings.set_openpgp_of(
            &id,
            Protection {
                sign: true,
                encrypt: false,
                scheme: Scheme::OpenPgp,
            },
        );
        assert_eq!(nimbra.scheme_for(&id), Some(Scheme::Smime));
        assert_eq!(nimbra.settings.protection_of(&id).scheme, Scheme::Smime);
        // With the certificate gone, nothing is left to choose between.
        nimbra.remove_certificate(&id, cx);
        assert_eq!(nimbra.settings.scheme_of(&id), None);
        assert_eq!(nimbra.scheme_for(&id), Some(Scheme::OpenPgp));
    });
    cx.run_until_parked();
    crate::settings::flush();
    assert_eq!(crate::settings::load().scheme_of(&id), None);
}

#[test]
fn the_sample_has_a_key_and_people_with_keys() {
    let (own, book) = crate::data::sample_openpgp();
    assert!(own.has_secret && own.is_for("luan@example.com"));
    let recipients = vec![
        "daniel@example.com".to_string(),
        "someone@example.org".to_string(),
    ];
    assert_eq!(
        crate::data::sample_missing_keys(&recipients, &book),
        vec!["someone@example.org".to_string()]
    );
    // Ana's key is only attached to her message, until it is added.
    assert!(!book.iter().any(|k| k.info.is_for("ana@example.com")));
    assert!(crate::data::sample_attached_key("ana@example.com").is_some());
}

#[test]
fn the_public_key_file_is_named_after_the_key() {
    let key = sample_key();
    let file = super::openpgp_keys::public_key_file(&key, "armored".into());
    assert_eq!(file.name, "OpenPGP_0x51A0D8E36F429C1D.asc");
    assert_eq!(file.mime, "application/pgp-keys");
    assert!(super::openpgp_keys::is_key_file("Application/PGP-Keys"));
    assert!(!super::openpgp_keys::is_key_file(
        "application/pgp-signature"
    ));
}

#[test]
fn a_decrypted_thread_previews_its_own_text_in_the_list_and_search() {
    use crate::smime::{Encryption, Security};
    let mut mail = crate::data::inbox().remove(0);
    mail.row.snippet = "-----BEGIN PGP MESSAGE-----".into();
    mail.row.latest_snippet = "Went through Button and Input".into();
    mail.row.loaded = true;
    // Not decrypted: the list's own snippet, as before.
    assert_eq!(
        super::finder::found_preview(&mail, &[]),
        "-----BEGIN PGP MESSAGE-----"
    );
    mail.row.header.security = Security {
        encryption: Encryption::Decrypted,
        scheme: Scheme::OpenPgp,
        ..Security::default()
    };
    assert_eq!(
        super::finder::found_preview(&mail, &[]),
        "Went through Button and Input"
    );
    let words = vec!["button".to_string()];
    assert!(super::finder::found_preview(&mail, &words).contains("Button"));
}
