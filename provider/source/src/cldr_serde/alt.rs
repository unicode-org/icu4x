// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use crate::source::source_issue;
use core::fmt::{self, Display};
use core::marker::PhantomData;
use core::str::FromStr;
use serde::{Deserialize, Deserializer};

const ALT_SEPARATOR: &str = "-alt-";
const MENU_SEPARATOR: &str = "-menu-";

#[derive(Hash, Eq, PartialEq, PartialOrd, Ord, Clone, Copy, Debug)]
pub(crate) enum Alt {
    Unknown,
    Short,
    Long,
    Variant,
    StandAlone,
    Official,
    /// Secondary name variant, used in languages and scripts.
    Secondary,
    /// Abbreviation for territory code `IO` (British Indian Ocean Territory).
    Biot,
    /// Alternate name for territory code `IO` (British Indian Ocean Territory) mapping to "Chagos Archipelago".
    Chagos,
    /// "menu" variant, which is being replaced by `menu=core|extension`, but is still in CLDR.
    Menu,
}

#[cfg(feature = "unstable")]
impl Alt {
    /// Returns the string representation of the `Alt` variant, or `None` if `Unknown`.
    pub fn as_str(self) -> Option<&'static str> {
        match self {
            Alt::Short => Some("short"),
            Alt::Long => Some("long"),
            Alt::Variant => Some("variant"),
            Alt::StandAlone => Some("stand-alone"),
            Alt::Official => Some("official"),
            Alt::Secondary => Some("secondary"),
            Alt::Biot => Some("biot"),
            Alt::Chagos => Some("chagos"),
            Alt::Menu => Some("menu"),
            Alt::Unknown => None,
        }
    }
}

impl FromStr for Alt {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "short" => Ok(Alt::Short),
            "long" => Ok(Alt::Long),
            "variant" => Ok(Alt::Variant),
            "stand-alone" => Ok(Alt::StandAlone),
            "official" => Ok(Alt::Official),
            "secondary" => Ok(Alt::Secondary),
            "biot" => Ok(Alt::Biot),
            "chagos" => Ok(Alt::Chagos),
            "menu" => Ok(Alt::Menu),
            _ => Err(()),
        }
    }
}

#[derive(Hash, Eq, PartialEq, PartialOrd, Ord, Clone, Copy, Debug)]
pub(crate) enum Menu {
    Unknown,
    Core,
    Extension,
}

#[cfg(feature = "unstable")]
impl Menu {
    /// Returns the string representation of the `Menu` variant, or `None` if `Unknown`.
    pub fn as_str(self) -> Option<&'static str> {
        match self {
            Menu::Core => Some("core"),
            Menu::Extension => Some("extension"),
            Menu::Unknown => None,
        }
    }
}

impl FromStr for Menu {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "core" => Ok(Menu::Core),
            "extension" => Ok(Menu::Extension),
            _ => Err(()),
        }
    }
}

impl<T> From<T> for WithAlt<T> {
    fn from(t: T) -> Self {
        WithAlt {
            t,
            alt: None,
            menu: None,
        }
    }
}

#[derive(Hash, Eq, PartialEq, PartialOrd, Ord, Clone, Debug)]
pub(crate) struct WithAlt<T> {
    pub(crate) t: T,
    pub(crate) alt: Option<Alt>,
    pub(crate) menu: Option<Menu>,
}

impl<'de, T> Deserialize<'de> for WithAlt<T>
where
    T: FromStr,
    T::Err: Display,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct Visitor<T>(PhantomData<T>);

        impl<'de, T> serde::de::Visitor<'de> for Visitor<T>
        where
            T: FromStr,
            T::Err: Display,
        {
            type Value = WithAlt<T>;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a string with optional -alt- or -menu- suffix")
            }

            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                if let Some((subtag_str, menu_str)) = v.split_once(MENU_SEPARATOR) {
                    let subtag = T::from_str(subtag_str).map_err(E::custom)?;
                    let menu = match Menu::from_str(menu_str) {
                        Ok(m) => m,
                        Err(_) => {
                            source_issue!(Default::default(), "Unknown menu variant: {}", menu_str);
                            Menu::Unknown
                        }
                    };
                    Ok(WithAlt {
                        t: subtag,
                        alt: None,
                        menu: Some(menu),
                    })
                } else if let Some((subtag_str, alt_str)) = v.split_once(ALT_SEPARATOR) {
                    let subtag = T::from_str(subtag_str).map_err(E::custom)?;
                    let alt = match Alt::from_str(alt_str) {
                        Ok(a) => a,
                        Err(_) => {
                            source_issue!(Default::default(), "Unknown alt variant: {}", alt_str);
                            Alt::Unknown
                        }
                    };
                    Ok(WithAlt {
                        t: subtag,
                        alt: Some(alt),
                        menu: None,
                    })
                } else {
                    let subtag = T::from_str(v).map_err(E::custom)?;
                    Ok(WithAlt {
                        t: subtag,
                        alt: None,
                        menu: None,
                    })
                }
            }
        }

        deserializer.deserialize_str(Visitor(PhantomData))
    }
}
