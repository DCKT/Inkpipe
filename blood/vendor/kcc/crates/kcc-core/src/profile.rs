use crate::error::{Error, Result};

#[derive(Debug, Clone, Copy)]
pub struct Profile {
    pub id: &'static str,
    pub name: &'static str,
    pub width: u32,
    pub height: u32,
    pub color: bool,
}

pub const PROFILES: &[Profile] = &[
    Profile { id: "kobo-clara", name: "Kobo Clara HD / 2E / BW", width: 1072, height: 1448, color: false },
    Profile { id: "kobo-libra", name: "Kobo Libra H2O / 2", width: 1264, height: 1680, color: false },
    Profile { id: "kobo-libra-colour", name: "Kobo Libra Colour", width: 1264, height: 1680, color: true },
    Profile { id: "kobo-clara-colour", name: "Kobo Clara Colour", width: 1072, height: 1448, color: true },
    Profile { id: "kobo-sage", name: "Kobo Sage / Forma", width: 1440, height: 1920, color: false },
    Profile { id: "kobo-elipsa", name: "Kobo Elipsa / 2E", width: 1404, height: 1872, color: false },
    Profile { id: "kobo-mini-touch", name: "Kobo Mini / Touch", width: 600, height: 800, color: false },
    Profile { id: "kobo-glo", name: "Kobo Glo", width: 768, height: 1024, color: false },
    Profile { id: "kobo-glo-hd", name: "Kobo Glo HD", width: 1072, height: 1448, color: false },
    Profile { id: "kobo-aura", name: "Kobo Aura", width: 758, height: 1024, color: false },
    Profile { id: "kobo-aura-hd", name: "Kobo Aura HD", width: 1080, height: 1440, color: false },
    Profile { id: "kobo-aura-h2o", name: "Kobo Aura H2O", width: 1080, height: 1430, color: false },
    Profile { id: "kobo-nia", name: "Kobo Nia", width: 758, height: 1024, color: false },
    Profile { id: "kobo-aura-one", name: "Kobo Aura One", width: 1404, height: 1872, color: false },
];

/// KCC's own profile ids, accepted (case-insensitively) so a wrapper written for KCC keeps working.
pub const KCC_ALIASES: &[(&str, &str)] = &[
    ("KoMT", "kobo-mini-touch"),
    ("KoG", "kobo-glo"),
    ("KoGHD", "kobo-glo-hd"),
    ("KoA", "kobo-aura"),
    ("KoAHD", "kobo-aura-hd"),
    ("KoAH2O", "kobo-aura-h2o"),
    ("KoAO", "kobo-aura-one"),
    ("KoN", "kobo-nia"),
    ("KoC", "kobo-clara"),
    ("KoCC", "kobo-clara-colour"),
    ("KoL", "kobo-libra"),
    ("KoLC", "kobo-libra-colour"),
    ("KoF", "kobo-sage"),
    ("KoS", "kobo-sage"),
    ("KoE", "kobo-elipsa"),
];

/// Look a profile up by our id or by a KCC id.
pub fn find(id: &str) -> Result<&'static Profile> {
    let wanted = KCC_ALIASES
        .iter()
        .find(|(alias, _)| alias.eq_ignore_ascii_case(id))
        .map_or(id, |(_, ours)| *ours);
    PROFILES
        .iter()
        .find(|p| p.id.eq_ignore_ascii_case(wanted))
        .ok_or_else(|| Error::UnknownProfile(id.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kcc_ids_resolve_case_insensitively() {
        assert_eq!(find("KoLC").unwrap().id, "kobo-libra-colour");
        assert_eq!(find("kolc").unwrap().id, "kobo-libra-colour");
        assert_eq!(find("kobo-clara").unwrap().id, "kobo-clara");
        assert!(find("KoBO").is_err());
    }

    #[test]
    fn every_alias_points_at_a_real_profile() {
        for (_, ours) in KCC_ALIASES {
            assert!(PROFILES.iter().any(|p| p.id == *ours), "{ours}");
        }
    }
}
