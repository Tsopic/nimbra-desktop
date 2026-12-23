//! An account's S/MIME certificate, imported and removed (in GPUI's test app, as
//! `app_tests`; the keychain in memory).

use super::app_tests::launched_with;
use crate::smime::Protection;
use nimbra_core::testing::Fake;

#[test]
fn a_removed_certificate_takes_its_defaults_with_it() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[fake]);
    let id = ids[0].clone();
    let both = Protection {
        sign: true,
        encrypt: true,
        scheme: crate::smime::Scheme::Smime,
    };
    nimbra.update(cx, |nimbra, cx| {
        nimbra.settings.set_smime_of(&id, both);
        nimbra.save_settings(cx);
        // Without a certificate here, a new message asks for neither.
        assert_eq!(nimbra.new_protection(&id), Protection::default());
        nimbra.certificate_imported(id.clone(), crate::data::sample_certificate(), cx);
        assert_eq!(nimbra.new_protection(&id), both);

        nimbra.remove_certificate(&id, cx);
        assert!(nimbra.certificate_of(&id).is_none());
        assert_eq!(nimbra.new_protection(&id), Protection::default());
        // A certificate imported again starts with nothing asked for.
        assert_eq!(nimbra.settings.smime_of(&id), Protection::default());
    });
    cx.run_until_parked();
    crate::settings::flush();
    // Nor at the next launch.
    assert_eq!(crate::settings::load().smime_of(&id), Protection::default());
}
