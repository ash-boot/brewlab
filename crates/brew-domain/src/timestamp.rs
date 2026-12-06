//! Instant UTC (spec §0 : UTC en base, affichage Europe/Paris côté client).

use core::fmt;
use core::ops::Sub;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use time::format_description::well_known::Rfc3339;
use time::{OffsetDateTime, SignedDuration, UtcDateTime, UtcOffset};

/// Instant UTC, sérialisé en RFC 3339 (`2026-12-06T14:03:00Z`).
///
/// Borné aux années 0000 à 9999, celles que RFC 3339 sait écrire : tout `Timestamp` se
/// formate donc sans erreur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Timestamp(UtcDateTime);

const MIN_YEAR: i32 = 0;
const MAX_YEAR: i32 = 9999;

impl Timestamp {
    /// `None` hors des années 0000 à 9999.
    pub const fn from_utc(dt: UtcDateTime) -> Option<Self> {
        let year = dt.year();
        if year >= MIN_YEAR && year <= MAX_YEAR {
            Some(Self(dt))
        } else {
            None
        }
    }

    pub const fn as_utc(self) -> UtcDateTime {
        self.0
    }

    /// Instant à `ms` millisecondes de l'époque Unix ; `None` hors des années 0000 à 9999.
    pub fn from_unix_millis(ms: i64) -> Option<Self> {
        UtcDateTime::from_unix_timestamp_nanos(i128::from(ms) * 1_000_000)
            .ok()
            .and_then(Self::from_utc)
    }

    /// `self + d` ; `None` si le résultat sort des années 0000 à 9999.
    pub fn checked_add(self, d: SignedDuration) -> Option<Self> {
        self.0.checked_add(d).and_then(Self::from_utc)
    }

    fn to_rfc3339(self) -> String {
        self.0
            .to_offset(UtcOffset::UTC)
            .format(&Rfc3339)
            .unwrap_or_else(|_| unreachable!("années 0000 à 9999 : toujours formatable"))
    }
}

impl Sub for Timestamp {
    type Output = SignedDuration;
    fn sub(self, rhs: Self) -> SignedDuration {
        self.0 - rhs.0
    }
}

impl fmt::Display for Timestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_rfc3339())
    }
}

impl Serialize for Timestamp {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_rfc3339())
    }
}

impl<'de> Deserialize<'de> for Timestamp {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = <std::borrow::Cow<'de, str>>::deserialize(d)?;
        let dt = OffsetDateTime::parse(&s, &Rfc3339).map_err(serde::de::Error::custom)?;
        // Un décalage peut faire sortir de 0000–9999 (0000-01-01T00:00:00+01:00).
        Timestamp::from_utc(dt.to_utc())
            .ok_or_else(|| serde::de::Error::custom("instant hors des années 0000 à 9999"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rfc3339_aller_retour_et_normalisation_utc() {
        let t: Timestamp = serde_json::from_str("\"2026-12-06T15:03:00+01:00\"").unwrap();
        assert_eq!(
            serde_json::to_string(&t).unwrap(),
            "\"2026-12-06T14:03:00Z\""
        );
    }

    #[test]
    fn hors_0000_9999_refuse_sans_panique() {
        assert!(Timestamp::from_unix_millis(-62_200_000_000_000).is_none());
        assert!(Timestamp::from_unix_millis(253_402_300_800_000).is_none()); // 10000-01-01
        let t = Timestamp::from_unix_millis(0).unwrap();
        assert!(t.checked_add(SignedDuration::days(1_000_000_000)).is_none());
        assert!(serde_json::from_str::<Timestamp>("\"0000-01-01T00:00:00+01:00\"").is_err());
    }
}
