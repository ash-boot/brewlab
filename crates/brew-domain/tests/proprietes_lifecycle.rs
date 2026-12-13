//! Cycle de vie du lot : critères M1 (spec §15) et règles de `docs/design/brew-domain-lot.md`.

use brew_domain::Timestamp;
use brew_domain::batch::lifecycle::{
    BatchStatus as S, Command, Context, Effect, Lifecycle, LifecycleError, Operation, Transition,
    allows, can_delete, check_delete, decide,
};
use proptest::prelude::*;

/// Arêtes du §7.1, écrites indépendamment de l'implémentation.
const EDGES: &[(S, Transition, S)] = &[
    (S::Planned, Transition::StartBrewday, S::Brewday),
    (S::Brewday, Transition::StartFermentation, S::Fermentation),
    (
        S::Fermentation,
        Transition::StartConditioning,
        S::Conditioning,
    ),
    (S::Conditioning, Transition::Finish, S::Finished),
    (S::Planned, Transition::Abandon, S::Abandoned),
    (S::Brewday, Transition::Abandon, S::Abandoned),
    (S::Fermentation, Transition::Abandon, S::Abandoned),
    (S::Conditioning, Transition::Abandon, S::Abandoned),
];

fn edge(from: S, t: Transition) -> Option<S> {
    EDGES
        .iter()
        .find(|(f, tt, _)| *f == from && *tt == t)
        .map(|(_, _, to)| *to)
}

fn ts(min: i64) -> Timestamp {
    Timestamp::from_unix_millis(1_800_000_000_000 + min * 60_000).unwrap()
}

fn ctx(now: i64) -> Context {
    Context {
        now: ts(now),
        equipment_chosen: true,
        pitch_checked_at: None,
        has_brew_data: false,
    }
}

fn transition_of(cmd: &Command) -> Option<Transition> {
    match cmd {
        Command::StartBrewday => Some(Transition::StartBrewday),
        Command::StartFermentation => Some(Transition::StartFermentation),
        Command::StartConditioning => Some(Transition::StartConditioning),
        Command::Finish => Some(Transition::Finish),
        Command::Abandon { .. } => Some(Transition::Abandon),
        Command::UndoLast => None,
    }
}

fn command() -> impl Strategy<Value = Command> {
    let reason = prop_oneof![
        Just(String::new()),
        Just("   ".to_owned()),
        Just("\t\n".to_owned()),
        Just("infection".to_owned()),
        Just("  empâtage raté ".to_owned()),
    ];
    prop_oneof![
        Just(Command::StartBrewday),
        Just(Command::StartFermentation),
        Just(Command::StartConditioning),
        Just(Command::Finish),
        reason.prop_map(|reason| Command::Abandon { reason }),
        Just(Command::UndoLast),
        Just(Command::UndoLast),
    ]
}

fn step() -> impl Strategy<Value = (Command, bool, bool, Option<i64>)> {
    (
        command(),
        any::<bool>(),
        any::<bool>(),
        proptest::option::of(0i64..1_000),
    )
}

proptest! {
    /// Aucune séquence de commandes ne sort du §7.1 : chaque commande acceptée prend une arête
    /// du §7.1 ou annule exactement la précédente ; une commande refusée ne change rien.
    /// Le modèle de référence prédit aussi quelles commandes doivent être acceptées.
    #[test]
    fn aucune_sequence_ne_sort_du_7_1(steps in prop::collection::vec(step(), 0..40)) {
        let mut lc = Lifecycle::new();
        // Modèle de référence : dernière transition annulable (transition, départ, arrivée).
        let mut last: Option<(Transition, S, S)> = None;

        for (i, (cmd, equipment, brew_data, pitch)) in steps.into_iter().enumerate() {
            let now = i as i64 * 10;
            let c = Context {
                now: ts(now),
                equipment_chosen: equipment,
                pitch_checked_at: pitch.map(ts),
                has_brew_data: brew_data,
            };
            let from = lc.status();
            let expected_ok = match &cmd {
                Command::UndoLast => match last {
                    Some((t, _, _)) => t != Transition::StartBrewday || !brew_data,
                    None => false,
                },
                Command::Abandon { reason } => {
                    edge(from, Transition::Abandon).is_some() && !reason.trim().is_empty()
                }
                Command::StartBrewday => edge(from, Transition::StartBrewday).is_some() && equipment,
                other => edge(from, transition_of(other).unwrap()).is_some(),
            };

            let result = decide(&lc, cmd.clone(), &c);
            prop_assert_eq!(result.is_ok(), expected_ok, "{:?} depuis {:?} : {:?}", cmd, from, result);

            if let Ok(d) = result {
                let to = d.lifecycle.status();
                match transition_of(&cmd) {
                    Some(t) => {
                        prop_assert_eq!(Some(to), edge(from, t));
                        last = Some((t, from, to));
                    }
                    None => {
                        let (t, l_from, l_to) = last.take().unwrap();
                        prop_assert_eq!(from, l_to);
                        prop_assert_eq!(to, l_from);
                        let correction = Effect::RecordCorrection { undone: t, from: l_to, to: l_from };
                        prop_assert!(d.effects.contains(&correction));
                    }
                }
                lc = d.lifecycle;
            }

            // Invariants des dates.
            prop_assert_eq!(lc.abandoned_at().is_some(), lc.status() == S::Abandoned);
            prop_assert_eq!(lc.abandon_reason().is_some(), lc.status() == S::Abandoned);
            // En fût dès la garde ; un lot abandonné garde la date s'il y était.
            let en_fut = match lc.status() {
                S::Conditioning | S::Finished => true,
                S::Abandoned => lc.history().last().is_some_and(|r| r.from == S::Conditioning),
                _ => false,
            };
            prop_assert_eq!(lc.packaged_at().is_some(), en_fut);
            if matches!(lc.status(), S::Fermentation | S::Conditioning | S::Finished) {
                prop_assert!(lc.pitched_at().is_some());
            }
            if matches!(lc.status(), S::Planned | S::Brewday) {
                prop_assert!(lc.pitched_at().is_none());
            }
        }
    }

    /// `undo_last` refusé au-delà de la dernière transition : deux annulations de suite,
    /// la seconde échoue, quel que soit le chemin.
    #[test]
    fn undo_un_seul_niveau(steps in prop::collection::vec(step(), 0..20)) {
        let mut lc = Lifecycle::new();
        for (i, (cmd, equipment, _, _)) in steps.into_iter().enumerate() {
            let c = Context { equipment_chosen: equipment, ..ctx(i as i64) };
            if let Ok(d) = decide(&lc, cmd, &c) {
                lc = d.lifecycle;
            }
        }
        if let Ok(d) = decide(&lc, Command::UndoLast, &ctx(1_000)) {
            prop_assert_eq!(
                decide(&d.lifecycle, Command::UndoLast, &ctx(1_001)).err(),
                Some(LifecycleError::UndoUnavailable)
            );
        }
    }
}

/// Avance un lot jusqu'à `status` par le chemin nominal.
fn lot_en(status: S) -> Lifecycle {
    let path = [
        (S::Brewday, Command::StartBrewday),
        (S::Fermentation, Command::StartFermentation),
        (S::Conditioning, Command::StartConditioning),
        (S::Finished, Command::Finish),
    ];
    let mut lc = Lifecycle::new();
    if status == S::Planned {
        return lc;
    }
    if status == S::Abandoned {
        return decide(
            &lc,
            Command::Abandon {
                reason: "test".into(),
            },
            &ctx(0),
        )
        .unwrap()
        .lifecycle;
    }
    for (i, (target, cmd)) in path.into_iter().enumerate() {
        lc = decide(&lc, cmd, &ctx(i as i64)).unwrap().lifecycle;
        if target == status {
            break;
        }
    }
    lc
}

#[test]
fn undo_sur_historique_vide() {
    assert_eq!(
        decide(&Lifecycle::new(), Command::UndoLast, &ctx(0)).err(),
        Some(LifecycleError::UndoUnavailable)
    );
}

#[test]
fn abandon_refuse_sans_motif() {
    for reason in ["", " ", "\t\n "] {
        let r = decide(
            &lot_en(S::Brewday),
            Command::Abandon {
                reason: reason.into(),
            },
            &ctx(9),
        );
        assert_eq!(r.err(), Some(LifecycleError::AbandonReasonRequired));
    }
}

#[test]
fn abandon_refuse_depuis_un_etat_terminal() {
    for status in [S::Finished, S::Abandoned] {
        let r = decide(
            &lot_en(status),
            Command::Abandon {
                reason: "raté".into(),
            },
            &ctx(9),
        );
        assert_eq!(
            r.err(),
            Some(LifecycleError::TransitionNotAllowed {
                from: status,
                transition: Transition::Abandon
            })
        );
    }
}

#[test]
fn abandon_enregistre_le_motif_nettoye() {
    let d = decide(
        &lot_en(S::Fermentation),
        Command::Abandon {
            reason: "  infection ".into(),
        },
        &ctx(9),
    )
    .unwrap();
    assert_eq!(d.lifecycle.abandon_reason(), Some("infection"));
    assert_eq!(d.lifecycle.abandoned_at(), Some(ts(9)));
    assert!(d.effects.contains(&Effect::StopFermentationTracking));
    assert!(d.effects.contains(&Effect::ReleaseSensorsAndFermenter));
}

#[test]
fn suppression_refusee_hors_planned() {
    for status in S::ALL {
        assert_eq!(can_delete(status), status == S::Planned, "{status:?}");
        let expected = if status == S::Planned {
            Ok(())
        } else {
            Err(LifecycleError::DeleteNotPlanned)
        };
        assert_eq!(check_delete(status), expected);
    }
}

#[test]
fn operations_par_statut() {
    for status in S::ALL {
        let actif = matches!(status, S::Brewday | S::Fermentation | S::Conditioning);
        assert_eq!(allows(status, Operation::StepEvent), actif, "{status:?}");
        assert_eq!(allows(status, Operation::StepActual), actif, "{status:?}");
        assert_eq!(allows(status, Operation::Measurement), actif, "{status:?}");
        assert!(allows(status, Operation::Note), "{status:?}");
    }
}

#[test]
fn start_brewday_exige_un_equipement() {
    let c = Context {
        equipment_chosen: false,
        ..ctx(0)
    };
    assert_eq!(
        decide(&Lifecycle::new(), Command::StartBrewday, &c).err(),
        Some(LifecycleError::EquipmentRequired)
    );
}

#[test]
fn pitched_at_prend_la_coche_ensemencement() {
    let lc = lot_en(S::Brewday);
    let c = Context {
        pitch_checked_at: Some(ts(3)),
        ..ctx(50)
    };
    let d = decide(&lc, Command::StartFermentation, &c).unwrap();
    assert_eq!(d.lifecycle.pitched_at(), Some(ts(3)));
    let d = decide(&lc, Command::StartFermentation, &ctx(50)).unwrap();
    assert_eq!(d.lifecycle.pitched_at(), Some(ts(50)));
}

#[test]
fn pitched_at_ignore_une_coche_hors_du_brassage() {
    // Brassage démarré à ts(0) ; horloge client en avance (ts(60) > now) ou en retard (< 0).
    let lc = lot_en(S::Brewday);
    for pitch in [60, -5] {
        let c = Context {
            pitch_checked_at: Some(ts(pitch)),
            ..ctx(50)
        };
        let d = decide(&lc, Command::StartFermentation, &c).unwrap();
        assert_eq!(d.lifecycle.pitched_at(), Some(ts(50)), "coche à {pitch}");
    }
}

#[test]
fn undo_refuse_si_historique_incoherent() {
    // Historique qui n'aboutit pas au statut courant (donnée stockée corrompue).
    let lc = lot_en(S::Conditioning);
    let mut json = serde_json::to_value(&lc).unwrap();
    json["status"] = serde_json::json!("abandoned");
    let lc: Lifecycle = serde_json::from_value(json).unwrap();
    assert_eq!(
        decide(&lc, Command::UndoLast, &ctx(9)).err(),
        Some(LifecycleError::UndoUnavailable)
    );
}

#[test]
fn undo_start_brewday_refuse_avec_donnees() {
    let lc = lot_en(S::Brewday);
    let c = Context {
        has_brew_data: true,
        ..ctx(9)
    };
    assert_eq!(
        decide(&lc, Command::UndoLast, &c).err(),
        Some(LifecycleError::UndoHasBrewData)
    );
    let d = decide(&lc, Command::UndoLast, &ctx(9)).unwrap();
    assert_eq!(d.lifecycle.status(), S::Planned);
    assert!(d.effects.contains(&Effect::DiscardSnapshotsAndPlan));
}

#[test]
fn undo_abandon_restaure_sans_relancer_le_suivi() {
    let lc = lot_en(S::Fermentation);
    let pitched = lc.pitched_at();
    let lc = decide(
        &lc,
        Command::Abandon {
            reason: "fuite".into(),
        },
        &ctx(9),
    )
    .unwrap()
    .lifecycle;
    let d = decide(&lc, Command::UndoLast, &ctx(10)).unwrap();
    assert_eq!(d.lifecycle.status(), S::Fermentation);
    assert_eq!(d.lifecycle.pitched_at(), pitched);
    assert_eq!(d.lifecycle.abandon_reason(), None);
    assert!(d.effects.contains(&Effect::ProposeFermentationTracking));
    assert!(!d.effects.contains(&Effect::GenerateFermentationPlan));
}

#[test]
fn passage_en_garde_met_en_fut_et_libere_le_fermenteur() {
    let d = decide(
        &lot_en(S::Fermentation),
        Command::StartConditioning,
        &ctx(9),
    )
    .unwrap();
    assert_eq!(d.lifecycle.status(), S::Conditioning);
    assert_eq!(d.lifecycle.packaged_at(), Some(ts(9)));
    assert_eq!(
        d.effects,
        vec![
            Effect::StopFermentationTracking,
            Effect::CloseBatchAlarms,
            Effect::ReleaseSensorsAndFermenter,
        ]
    );
}

#[test]
fn undo_start_conditioning_efface_packaged_at_et_propose_le_suivi() {
    let d = decide(&lot_en(S::Conditioning), Command::UndoLast, &ctx(9)).unwrap();
    assert_eq!(d.lifecycle.status(), S::Fermentation);
    assert_eq!(d.lifecycle.packaged_at(), None);
    assert!(d.lifecycle.pitched_at().is_some());
    assert!(d.effects.contains(&Effect::ProposeFermentationTracking));
    assert!(!d.effects.contains(&Effect::GenerateFermentationPlan));
}

#[test]
fn finish_et_son_annulation_gardent_packaged_at() {
    let garde = lot_en(S::Conditioning);
    let fini = decide(&garde, Command::Finish, &ctx(9)).unwrap();
    assert_eq!(fini.lifecycle.packaged_at(), garde.packaged_at());
    assert!(fini.effects.is_empty());
    let annule = decide(&fini.lifecycle, Command::UndoLast, &ctx(10)).unwrap();
    assert_eq!(annule.lifecycle.status(), S::Conditioning);
    assert_eq!(annule.lifecycle.packaged_at(), garde.packaged_at());
}

#[test]
fn une_nouvelle_transition_rouvre_l_annulation() {
    let lc = lot_en(S::Fermentation);
    let lc = decide(&lc, Command::UndoLast, &ctx(9)).unwrap().lifecycle;
    let lc = decide(&lc, Command::StartFermentation, &ctx(10))
        .unwrap()
        .lifecycle;
    assert!(decide(&lc, Command::UndoLast, &ctx(11)).is_ok());
}
