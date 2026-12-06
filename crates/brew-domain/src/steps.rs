//! Exécution des étapes par journal d'événements (spec §7.3, ADR-0015).
//!
//! L'état d'une étape n'est jamais stocké : [`step_state`] le dérive de ses [`StepEvent`],
//! triés par `(client_ts, id)`. La même fonction tourne sur le serveur et dans la PWA (wasm).

use std::collections::HashSet;

use brew_core::Minutes;
use serde::{Deserialize, Serialize};
use time::SignedDuration;

use crate::Timestamp;
use crate::ids::{StepEventId, StepId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepEventKind {
    Started,
    Paused,
    Resumed,
    Ended,
    Checked,
    Unchecked,
}

/// Événement d'étape, en ajout seul. `id` est créé par le client (clé d'idempotence).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepEvent {
    pub id: StepEventId,
    pub step_id: StepId,
    pub kind: StepEventKind,
    /// Horodatage du client : fait foi pour l'ordre et les durées.
    pub client_ts: Timestamp,
    pub received_at: Timestamp,
}

/// Minuteur d'une étape, indépendant de la coche.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "state")]
pub enum Timer {
    Idle,
    Running { since: Timestamp },
    Paused,
    Ended,
}

/// Événement ignoré par le calcul : sans effet dans l'état où il s'applique.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Anomaly {
    pub event: StepEventId,
    pub kind: StepEventKind,
    /// Minuteur au moment de l'événement.
    pub timer: Timer,
    /// Coche au moment de l'événement.
    pub checked: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepState {
    pub timer: Timer,
    pub checked: bool,
    /// Horodatage client de la coche en vigueur (date `pitched_at` pour l'ensemencement).
    pub checked_at: Option<Timestamp>,
    /// Σ des intervalles où le minuteur tournait, jusqu'à `now`.
    pub active: SignedDuration,
    /// Durée prévue − `active` ; négative en dépassement ; `None` sans durée prévue.
    pub remaining: Option<SignedDuration>,
    /// Événements ignorés, dans l'ordre chronologique.
    pub anomalies: Vec<Anomaly>,
}

/// État d'une étape à l'instant `now`, dérivé de ses événements.
///
/// Fonction totale : aucun événement n'est refusé. Un `id` présent plusieurs fois n'est compté
/// qu'une fois. `events` ne doit contenir que des événements de l'étape (non vérifié).
pub fn step_state(planned: Option<Minutes>, events: &[StepEvent], now: Timestamp) -> StepState {
    let mut sorted: Vec<&StepEvent> = events.iter().collect();
    sorted.sort_by_key(|e| (e.client_ts, e.id, e.kind));
    let mut seen = HashSet::new();

    let mut timer = Timer::Idle;
    let mut checked_at: Option<Timestamp> = None;
    let mut active = SignedDuration::ZERO;
    let mut anomalies = Vec::new();

    for ev in sorted.into_iter().filter(|e| seen.insert(e.id)) {
        let ts = ev.client_ts;
        let checked = checked_at.is_some();
        let next = match (timer, ev.kind) {
            (Timer::Idle, StepEventKind::Started)
            | (Timer::Paused | Timer::Ended, StepEventKind::Resumed) => {
                Some(Timer::Running { since: ts })
            }
            (Timer::Running { since }, StepEventKind::Paused) => {
                active = active.saturating_add(ts - since);
                Some(Timer::Paused)
            }
            (Timer::Running { since }, StepEventKind::Ended) => {
                active = active.saturating_add(ts - since);
                Some(Timer::Ended)
            }
            (Timer::Idle | Timer::Paused, StepEventKind::Ended) => Some(Timer::Ended),
            (_, StepEventKind::Checked) if !checked => {
                checked_at = Some(ts);
                Some(timer)
            }
            (_, StepEventKind::Unchecked) if checked => {
                checked_at = None;
                Some(timer)
            }
            _ => None,
        };
        match next {
            Some(t) => timer = t,
            None => anomalies.push(Anomaly {
                event: ev.id,
                kind: ev.kind,
                timer,
                checked,
            }),
        }
    }

    if let Timer::Running { since } = timer
        && now > since
    {
        active = active.saturating_add(now - since);
    }

    let remaining = planned
        .map(|m| SignedDuration::saturating_seconds_f64(m.value() * 60.0).saturating_sub(active));

    StepState {
        timer,
        checked: checked_at.is_some(),
        checked_at,
        active,
        remaining,
        anomalies,
    }
}
