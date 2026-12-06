//! État des étapes : critère M1 (spec §15) et ADR-0015.

use brew_core::Minutes;
use brew_domain::Timestamp;
use brew_domain::ids::{StepEventId, StepId};
use brew_domain::steps::{StepEvent, StepEventKind as K, Timer, step_state};
use proptest::prelude::*;
use time::SignedDuration;
use uuid::Uuid;

const T0: i64 = 1_800_000_000_000;

fn ts(sec: i64) -> Timestamp {
    Timestamp::from_unix_millis(T0 + sec * 1_000).unwrap()
}

fn ev(n: u128, kind: K, sec: i64) -> StepEvent {
    StepEvent {
        id: StepEventId::from_uuid(Uuid::from_u128(n)),
        step_id: StepId::from_uuid(Uuid::from_u128(0)),
        kind,
        client_ts: ts(sec),
        received_at: ts(sec + 5),
    }
}

fn kind() -> impl Strategy<Value = K> {
    prop_oneof![
        Just(K::Started),
        Just(K::Paused),
        Just(K::Resumed),
        Just(K::Ended),
        Just(K::Checked),
        Just(K::Unchecked),
    ]
}

/// Événements d'horodatages distincts (secondes tirées sans remise), mélangés.
fn distinct_events() -> impl Strategy<Value = (Vec<StepEvent>, Vec<StepEvent>)> {
    prop::collection::btree_set(0i64..10_000, 0..25)
        .prop_flat_map(|secs| {
            let n = secs.len();
            (Just(secs), prop::collection::vec(kind(), n))
        })
        .prop_map(|(secs, kinds)| {
            secs.into_iter()
                .zip(kinds)
                .enumerate()
                .map(|(i, (s, k))| ev(i as u128 + 1, k, s))
                .collect::<Vec<_>>()
        })
        .prop_flat_map(|events| (Just(events.clone()), Just(events).prop_shuffle()))
}

fn planned() -> impl Strategy<Value = Option<Minutes>> {
    proptest::option::of((0.0..120.0f64).prop_map(|m| Minutes::new(m).unwrap()))
}

proptest! {
    /// Une permutation de `StepEvent` d'horodatages distincts donne le même état.
    #[test]
    fn permutation_meme_etat((events, shuffled) in distinct_events(), p in planned(), now in 0i64..12_000) {
        prop_assert_eq!(step_state(p, &events, ts(now)), step_state(p, &shuffled, ts(now)));
    }

    /// Plus fort : avec des horodatages égaux (départage par `id`) et des événements rejoués
    /// par la file hors ligne, l'état ne dépend toujours pas de l'ordre d'arrivée.
    #[test]
    fn permutation_avec_egalites_et_rejeux(
        raw in prop::collection::vec((0i64..20, kind()), 0..25),
        replays in prop::collection::vec(any::<prop::sample::Index>(), 0..5),
        seed in any::<u64>(),
        p in planned(),
    ) {
        let events: Vec<_> = raw.iter().enumerate().map(|(i, (s, k))| ev(i as u128 + 1, *k, *s)).collect();
        let mut arrived = events.clone();
        if !events.is_empty() {
            arrived.extend(replays.iter().map(|ix| ix.get(&events).clone()));
        }
        // Mélange déterministe dérivé de `seed`.
        let mut x = seed | 1;
        for i in (1..arrived.len()).rev() {
            x ^= x << 13; x ^= x >> 7; x ^= x << 17;
            arrived.swap(i, (x % (i as u64 + 1)) as usize);
        }
        prop_assert_eq!(step_state(p, &events, ts(30)), step_state(p, &arrived, ts(30)));
    }

    /// Le temps actif ne dépasse jamais le temps écoulé depuis le premier événement.
    #[test]
    fn actif_borne((events, _) in distinct_events(), now in 0i64..12_000) {
        let s = step_state(None, &events, ts(now));
        prop_assert!(s.active >= SignedDuration::ZERO);
        let horizon = events.iter().map(|e| e.client_ts).max().map_or(ts(0), |m| m.max(ts(now)));
        prop_assert!(s.active <= horizon - ts(0));
    }
}

fn min(m: f64) -> Option<Minutes> {
    Some(Minutes::new(m).unwrap())
}

#[test]
fn decompte_avec_pause() {
    // 60 min prévues ; tourne 0–600 s, pause, reprend à 900 s ; on regarde à 1 200 s.
    let events = [
        ev(1, K::Started, 0),
        ev(2, K::Paused, 600),
        ev(3, K::Resumed, 900),
    ];
    let s = step_state(min(60.0), &events, ts(1_200));
    assert_eq!(s.timer, Timer::Running { since: ts(900) });
    assert_eq!(s.active, SignedDuration::seconds(900));
    assert_eq!(s.remaining, Some(SignedDuration::seconds(3_600 - 900)));
}

#[test]
fn depassement_negatif() {
    let s = step_state(min(1.0), &[ev(1, K::Started, 0)], ts(90));
    assert_eq!(s.remaining, Some(SignedDuration::seconds(-30)));
}

#[test]
fn sans_duree_prevue_pas_de_decompte() {
    let s = step_state(None, &[ev(1, K::Started, 0)], ts(90));
    assert_eq!(s.remaining, None);
    assert_eq!(s.active, SignedDuration::seconds(90));
}

#[test]
fn reprise_apres_fin_par_erreur_ne_compte_pas_l_intervalle() {
    let events = [
        ev(1, K::Started, 0),
        ev(2, K::Ended, 100),
        ev(3, K::Resumed, 400),
        ev(4, K::Ended, 500),
    ];
    let s = step_state(min(10.0), &events, ts(1_000));
    assert_eq!(s.timer, Timer::Ended);
    assert_eq!(s.active, SignedDuration::seconds(200));
    assert!(s.anomalies.is_empty());
}

#[test]
fn coche_et_minuteur_independants() {
    let events = [ev(1, K::Started, 0), ev(2, K::Checked, 10)];
    let s = step_state(min(5.0), &events, ts(60));
    assert!(s.checked);
    assert_eq!(s.checked_at, Some(ts(10)));
    assert_eq!(s.timer, Timer::Running { since: ts(0) });

    let s = step_state(None, &[ev(1, K::Ended, 0)], ts(60));
    assert_eq!(s.timer, Timer::Ended);
    assert!(!s.checked);
}

#[test]
fn decoche() {
    let events = [ev(1, K::Checked, 0), ev(2, K::Unchecked, 10)];
    let s = step_state(None, &events, ts(60));
    assert!(!s.checked);
    assert_eq!(s.checked_at, None);
}

#[test]
fn anomalies_ignorees_et_signalees() {
    let events = [
        ev(1, K::Paused, 0), // Paused sur Idle
        ev(2, K::Started, 10),
        ev(3, K::Started, 20), // Started deux fois
        ev(4, K::Checked, 30),
        ev(5, K::Checked, 40), // doublon de coche
        ev(6, K::Unchecked, 50),
        ev(7, K::Unchecked, 60), // décoche sans coche
    ];
    let s = step_state(None, &events, ts(100));
    let ignored: Vec<_> = s
        .anomalies
        .iter()
        .map(|a| a.event.as_uuid().as_u128())
        .collect();
    assert_eq!(ignored, [1, 3, 5, 7]);
    assert_eq!(s.timer, Timer::Running { since: ts(10) });
    assert_eq!(s.active, SignedDuration::seconds(90));
}

#[test]
fn horloge_client_en_avance_sur_now() {
    // Démarré « dans le futur » par une horloge client en avance : rien d'actif, pas de panique.
    let s = step_state(min(10.0), &[ev(1, K::Started, 500)], ts(100));
    assert_eq!(s.active, SignedDuration::ZERO);
}
