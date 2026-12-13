//! Cycle de vie du lot (spec §7.1, I23).
//!
//! [`decide`] dit si une commande est permise et ce qu'elle change ; elle n'applique rien.
//! Le serveur enregistre le nouveau [`Lifecycle`] et exécute les [`Effect`] renvoyés.
//!
//! ```text
//! planned ─start_brewday─▶ brewday ─start_fermentation─▶ fermentation
//!         ─start_conditioning─▶ conditioning ─finish─▶ finished
//! tout statut non terminal ─abandon(motif)─▶ abandoned
//! undo_last : annule la dernière transition, un seul niveau
//! ```

use core::fmt;

use serde::{Deserialize, Serialize};

use crate::Timestamp;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BatchStatus {
    Planned,
    Brewday,
    Fermentation,
    /// Garde : carbonatation puis garde en fût (spec I34).
    Conditioning,
    /// Terminé.
    Finished,
    /// Abandonné.
    Abandoned,
}

impl BatchStatus {
    pub const ALL: [BatchStatus; 6] = [
        BatchStatus::Planned,
        BatchStatus::Brewday,
        BatchStatus::Fermentation,
        BatchStatus::Conditioning,
        BatchStatus::Finished,
        BatchStatus::Abandoned,
    ];

    pub const fn is_terminal(self) -> bool {
        matches!(self, BatchStatus::Finished | BatchStatus::Abandoned)
    }
}

/// Transition avant du §7.1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Transition {
    StartBrewday,
    StartFermentation,
    StartConditioning,
    Finish,
    Abandon,
}

impl Transition {
    /// Arête `(départ, arrivée)` de la transition depuis `from`, si elle existe.
    pub const fn edge(self, from: BatchStatus) -> Option<BatchStatus> {
        use BatchStatus as S;
        match (self, from) {
            (Transition::StartBrewday, S::Planned) => Some(S::Brewday),
            (Transition::StartFermentation, S::Brewday) => Some(S::Fermentation),
            (Transition::StartConditioning, S::Fermentation) => Some(S::Conditioning),
            (Transition::Finish, S::Conditioning) => Some(S::Finished),
            (Transition::Abandon, s) if !s.is_terminal() => Some(S::Abandoned),
            _ => None,
        }
    }
}

/// Commande reçue de l'utilisateur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    StartBrewday,
    StartFermentation,
    StartConditioning,
    Finish,
    Abandon { reason: String },
    UndoLast,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecordKind {
    /// Transition appliquée.
    Applied,
    /// Annulation de la transition appliquée juste avant.
    Undone,
}

/// Entrée de l'historique du statut.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransitionRecord {
    pub kind: RecordKind,
    pub transition: Transition,
    pub from: BatchStatus,
    pub to: BatchStatus,
    pub at: Timestamp,
}

/// Statut du lot, son historique et les dates posées par les transitions (spec §4.3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lifecycle {
    status: BatchStatus,
    history: Vec<TransitionRecord>,
    pitched_at: Option<Timestamp>,
    packaged_at: Option<Timestamp>,
    abandoned_at: Option<Timestamp>,
    abandon_reason: Option<String>,
}

impl Default for Lifecycle {
    fn default() -> Self {
        Self::new()
    }
}

impl Lifecycle {
    /// Lot créé : `planned`, historique vide.
    pub const fn new() -> Self {
        Self {
            status: BatchStatus::Planned,
            history: Vec::new(),
            pitched_at: None,
            packaged_at: None,
            abandoned_at: None,
            abandon_reason: None,
        }
    }

    pub fn status(&self) -> BatchStatus {
        self.status
    }
    pub fn history(&self) -> &[TransitionRecord] {
        &self.history
    }
    pub fn pitched_at(&self) -> Option<Timestamp> {
        self.pitched_at
    }
    pub fn packaged_at(&self) -> Option<Timestamp> {
        self.packaged_at
    }
    pub fn abandoned_at(&self) -> Option<Timestamp> {
        self.abandoned_at
    }
    pub fn abandon_reason(&self) -> Option<&str> {
        self.abandon_reason.as_deref()
    }
}

/// Ce que le serveur sait et que le domaine ne peut pas lire lui-même.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Context {
    pub now: Timestamp,
    /// Un profil d'équipement est choisi pour le lot.
    pub equipment_chosen: bool,
    /// Instant de la coche « Ensemencement », si elle est cochée. Horloge du client :
    /// retenu seulement s'il tombe entre le début du brassage et `now`.
    pub pitch_checked_at: Option<Timestamp>,
    /// Le lot a des événements d'étape, des mesures ou des notes.
    pub has_brew_data: bool,
}

/// Effet que le serveur doit appliquer avec le nouveau statut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect {
    /// Copier recette, équipement et eau ; matérialiser le plan (ADR-0014, règle 7).
    SnapshotAndMaterialize,
    /// Enregistrer les versions du serveur et des firmwares (ADR-0004).
    RecordSoftwareVersions,
    GenerateFermentationPlan,
    /// Proposer de démarrer le suivi de fermentation (sans le démarrer).
    ProposeFermentationTracking,
    StopFermentationTracking,
    CloseBatchAlarms,
    ReleaseSensorsAndFermenter,
    /// Ne plus envoyer de push d'échéance pour les étapes du lot.
    CancelStepDeadlines,
    /// Replanifier les échéances des étapes encore en cours.
    RescheduleStepDeadlines,
    /// Annulation de `start_brewday` : snapshots et plan effacés.
    DiscardSnapshotsAndPlan,
    DiscardFermentationPlan,
    /// Journaliser l'annulation (`Correction`, spec §4.3).
    RecordCorrection {
        undone: Transition,
        from: BatchStatus,
        to: BatchStatus,
    },
}

/// Nouveau cycle de vie et effets à appliquer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decision {
    pub lifecycle: Lifecycle,
    pub effects: Vec<Effect>,
}

/// Commande refusée. L'état est inchangé.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LifecycleError {
    TransitionNotAllowed {
        from: BatchStatus,
        transition: Transition,
    },
    AbandonReasonRequired,
    UndoUnavailable,
    EquipmentRequired,
    UndoHasBrewData,
    DeleteNotPlanned,
}

impl LifecycleError {
    /// Code stable, repris dans les erreurs de l'API (RFC 9457).
    pub const fn code(self) -> &'static str {
        match self {
            LifecycleError::TransitionNotAllowed { .. } => "batch.transition_not_allowed",
            LifecycleError::AbandonReasonRequired => "batch.abandon_reason_required",
            LifecycleError::UndoUnavailable => "batch.undo_unavailable",
            LifecycleError::EquipmentRequired => "batch.equipment_required",
            LifecycleError::UndoHasBrewData => "batch.undo_has_brew_data",
            LifecycleError::DeleteNotPlanned => "batch.delete_not_planned",
        }
    }
}

impl fmt::Display for LifecycleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LifecycleError::TransitionNotAllowed { from, transition } => {
                write!(f, "transition {transition:?} impossible depuis {from:?}")
            }
            LifecycleError::AbandonReasonRequired => f.write_str("motif d'abandon requis"),
            LifecycleError::UndoUnavailable => f.write_str("aucune transition à annuler"),
            LifecycleError::EquipmentRequired => f.write_str("profil d'équipement requis"),
            LifecycleError::UndoHasBrewData => {
                f.write_str("le lot a des données de brassage : l'abandonner plutôt")
            }
            LifecycleError::DeleteNotPlanned => {
                f.write_str("seul un lot planifié se supprime : l'abandonner plutôt")
            }
        }
    }
}

impl std::error::Error for LifecycleError {}

/// Décide de l'effet d'une commande sur le cycle de vie, sans rien appliquer.
pub fn decide(lc: &Lifecycle, cmd: Command, ctx: &Context) -> Result<Decision, LifecycleError> {
    match cmd {
        Command::StartBrewday => forward(lc, Transition::StartBrewday, ctx, None),
        Command::StartFermentation => forward(lc, Transition::StartFermentation, ctx, None),
        Command::StartConditioning => forward(lc, Transition::StartConditioning, ctx, None),
        Command::Finish => forward(lc, Transition::Finish, ctx, None),
        Command::Abandon { reason } => forward(lc, Transition::Abandon, ctx, Some(reason)),
        Command::UndoLast => undo(lc, ctx),
    }
}

fn forward(
    lc: &Lifecycle,
    t: Transition,
    ctx: &Context,
    reason: Option<String>,
) -> Result<Decision, LifecycleError> {
    let from = lc.status;
    let to = t.edge(from).ok_or(LifecycleError::TransitionNotAllowed {
        from,
        transition: t,
    })?;

    let mut next = lc.clone();
    let effects = match t {
        Transition::StartBrewday => {
            if !ctx.equipment_chosen {
                return Err(LifecycleError::EquipmentRequired);
            }
            vec![
                Effect::SnapshotAndMaterialize,
                Effect::RecordSoftwareVersions,
            ]
        }
        Transition::StartFermentation => {
            next.pitched_at = Some(pitch_time(lc, ctx));
            vec![
                Effect::GenerateFermentationPlan,
                Effect::ProposeFermentationTracking,
            ]
        }
        // Mise en fût (spec I34) : la bière quitte le fermenteur.
        Transition::StartConditioning => {
            next.packaged_at = Some(ctx.now);
            vec![
                Effect::StopFermentationTracking,
                Effect::CloseBatchAlarms,
                Effect::ReleaseSensorsAndFermenter,
            ]
        }
        Transition::Finish => vec![],
        Transition::Abandon => {
            let reason = reason.as_deref().unwrap_or("").trim();
            if reason.is_empty() {
                return Err(LifecycleError::AbandonReasonRequired);
            }
            next.abandoned_at = Some(ctx.now);
            next.abandon_reason = Some(reason.to_owned());
            vec![
                Effect::StopFermentationTracking,
                Effect::CloseBatchAlarms,
                Effect::ReleaseSensorsAndFermenter,
                Effect::CancelStepDeadlines,
            ]
        }
    };

    next.status = to;
    next.history.push(TransitionRecord {
        kind: RecordKind::Applied,
        transition: t,
        from,
        to,
        at: ctx.now,
    });
    Ok(Decision {
        lifecycle: next,
        effects,
    })
}

/// `pitched_at` : la coche « Ensemencement » si elle est plausible, sinon `now`.
fn pitch_time(lc: &Lifecycle, ctx: &Context) -> Timestamp {
    let brewday_start = lc
        .history
        .iter()
        .rev()
        .find(|r| r.kind == RecordKind::Applied && r.transition == Transition::StartBrewday)
        .map(|r| r.at);
    match ctx.pitch_checked_at {
        Some(t) if t <= ctx.now && brewday_start.is_none_or(|start| t >= start) => t,
        _ => ctx.now,
    }
}

fn undo(lc: &Lifecycle, ctx: &Context) -> Result<Decision, LifecycleError> {
    let last = match lc.history.last() {
        // L'historique doit aboutir au statut courant ; sinon (donnée stockée incohérente),
        // annuler mènerait hors du §7.1.
        Some(r) if r.kind == RecordKind::Applied && r.to == lc.status => r,
        _ => return Err(LifecycleError::UndoUnavailable),
    };
    let t = last.transition;
    let (from, to) = (last.to, last.from);
    if t == Transition::StartBrewday && ctx.has_brew_data {
        return Err(LifecycleError::UndoHasBrewData);
    }

    let mut next = lc.clone();
    let mut effects = vec![Effect::RecordCorrection {
        undone: t,
        from,
        to,
    }];
    match t {
        Transition::StartBrewday => effects.push(Effect::DiscardSnapshotsAndPlan),
        Transition::StartFermentation => {
            next.pitched_at = None;
            effects.extend([
                Effect::StopFermentationTracking,
                Effect::DiscardFermentationPlan,
            ]);
        }
        Transition::StartConditioning => {
            next.packaged_at = None;
            // Capteurs et fermenteur ne sont pas rattachés d'office (spec §7.1).
            effects.push(Effect::ProposeFermentationTracking);
        }
        Transition::Finish => {}
        Transition::Abandon => {
            next.abandoned_at = None;
            next.abandon_reason = None;
            // Suivi, capteurs et fermenteur ne sont pas rattachés d'office (spec §7.1).
            effects.push(Effect::RescheduleStepDeadlines);
            if to == BatchStatus::Fermentation {
                effects.push(Effect::ProposeFermentationTracking);
            }
        }
    }

    next.status = to;
    next.history.push(TransitionRecord {
        kind: RecordKind::Undone,
        transition: t,
        from,
        to,
        at: ctx.now,
    });
    Ok(Decision {
        lifecycle: next,
        effects,
    })
}

/// Opération sur les données d'un lot, permise ou non selon le statut.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Operation {
    StepEvent,
    StepActual,
    Measurement,
    Note,
    Delete,
}

/// Ce que chaque statut autorise (note de conception, « Opérations par statut »).
pub const fn allows(status: BatchStatus, op: Operation) -> bool {
    use BatchStatus as S;
    match op {
        Operation::Note => true,
        Operation::Delete => matches!(status, S::Planned),
        Operation::StepEvent | Operation::StepActual | Operation::Measurement => {
            matches!(status, S::Brewday | S::Fermentation | S::Conditioning)
        }
    }
}

/// Suppression définitive : `planned` seulement (spec §7.1).
pub const fn can_delete(status: BatchStatus) -> bool {
    allows(status, Operation::Delete)
}

/// Comme [`can_delete`], avec l'erreur à renvoyer.
pub const fn check_delete(status: BatchStatus) -> Result<(), LifecycleError> {
    if can_delete(status) {
        Ok(())
    } else {
        Err(LifecycleError::DeleteNotPlanned)
    }
}
