use serde::{Deserialize, Serialize, de::{Unexpected, Visitor, IntoDeserializer}};
use pastey::paste;

use crate::utils::Base64;

macro_rules! serde_pattern {
    (
        ($regex:literal, $template:literal $(, $reject:expr)?) =>
        $(#[$meta:meta])*
        $vis:vis struct $name:ident {
            $(
                $(#[$field_meta:meta])*
                $f_vis:vis $field:ident : $ty:ty
            ),* $(,)?
        }
    ) => {
        $(#[$meta])*
        $vis struct $name {
            $(
                $(#[$field_meta])*
                $f_vis $field : $ty
            ),*
        }

        impl Serialize for $name {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where S: serde::Serializer {
                paste! {
                    let $name {$(
                        $field: [<f_ $field>]
                    ),*} = self;
                }
                serializer.serialize_str(&format!($template, $(paste! {
                    [<f_ $field>]
                }),*))
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                paste! {
                    let $name {$(
                        $field: [<f_ $field>]
                    ),*} = self;
                }
                write!(f, $template, $(paste! {
                    [<f_ $field>]
                }),*)
            }
        }

        impl <'de> Deserialize<'de> for $name {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where D: serde::Deserializer<'de> {
                static RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
                RE.get_or_init(|| regex::Regex::new(&format!(r"\A{}\z", $regex)).unwrap());
                struct ImplVisitor;
                impl <'de> Visitor<'de> for ImplVisitor {
                    type Value = $name;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                        write!(formatter, "A string matching \"\\A{}\\z\"", $regex)
                    }

                    fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
                    where E: serde::de::Error {
                        static RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
                        let re = RE.get_or_init(|| regex::Regex::new(&format!(r"\A{}\z", $regex)).unwrap());
                        let m = re.captures(v).ok_or_else(|| E::invalid_value(Unexpected::Str(v), &self))?;
                        $(
                            match $reject(v) {
                                None => {},
                                Some(e) => {
                                    Err(E::invalid_value(Unexpected::Str(v), &e))?
                                }
                            }
                        )?
                        Ok($name {$(
                            $field: <$ty as Deserialize>::deserialize(
                                m.name(stringify!($field)).ok_or_else(|| E::invalid_value(Unexpected::Str(v), &self))?.as_str().to_owned().into_deserializer()
                            )?
                        ),*})
                    }
                }

                deserializer.deserialize_str(ImplVisitor)
            }
        }

        impl TryFrom<String> for $name {
            type Error = serde::de::value::Error;

            fn try_from(value: String) -> Result<Self, Self::Error> {
                $name::deserialize(value.into_deserializer())
            }
        }

        impl TryFrom<&str> for $name {
            type Error = serde::de::value::Error;

            fn try_from(value: &str) -> Result<Self, Self::Error> {
                $name::deserialize(value.into_deserializer())
            }
        }
    };
}

serde_pattern! {
    (r"(?<tid>[234567abcdefghij][234567abcdefghijklmnopqrstuvwxyz]{12})", "{}") =>
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub(crate) struct TID {
        pub(crate) tid: String
    }
}

serde_pattern! {
    (r"(?<rkey>[A-Za-z0-9.\-_:~]{1,512})", "{}", |x: &str| {
        if x == ".." || x == "." {
            return Some("The literals '..' and '.' are not allowed as record keys");
        }
        None
    }) =>
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub(crate) struct RKey {
        pub(crate) rkey: String
    }
}

impl From<NSID> for RKey {
    fn from(value: NSID) -> Self {
        RKey { rkey: value.nsid }
    }
}

impl From<TID> for RKey {
    fn from(value: TID) -> Self {
        RKey { rkey: value.tid }
    }
}

serde_pattern! {
    (r"(?<nsid>[a-zA-Z]([a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?(\.[a-zA-Z0-9]([a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?)+(\.[a-zA-Z]([a-zA-Z0-9]{0,62})?))", "{}") =>
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub(crate) struct NSID {
        pub(crate) nsid: String
    }
}

serde_pattern! {
    (r"(?<handle>([a-zA-Z0-9]([a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?\.)+[a-zA-Z]([a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?)", "{}") =>
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub(crate) struct Handle {
        pub(crate) handle: String
    }
}

serde_pattern! {
    (r"(?<did>did:[a-z]+:[a-zA-Z0-9._:%-]*[a-zA-Z0-9._-])", "{}", |x: &str| {
        if x.len() > 2048 {
            return Some("NSID with 2048 or less characters")
        }
        None
    }) =>
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub(crate) struct DID {
        pub(crate) did: String
    }
}

serde_pattern! {
    (r"(?<did>did:[a-z]+:[a-zA-Z0-9._:%-]*[a-zA-Z0-9._-])#(?<fragment>[a-zA-Z0-9_-]+)", "{}#{}") =>
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub(crate) struct FragmentDID {
        pub(crate) did: DID,
        pub(crate) fragment: String
    }
}

serde_pattern! {
    (r"at:\/\/(?<did>[^/]+)\/(?<collection>[^/]+)\/(?<rkey>[^/]+)", "at://{}/{}/{}") =>
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub(crate) struct RecordUri {
        pub(crate) did: DID,
        pub(crate) collection: NSID,
        pub(crate) rkey: RKey
    }
}

serde_pattern! {
    (r"(?<cid>b[a-z2-7=]+)", "{}") =>
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub(crate) struct CID {
        pub(crate) cid: String
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub(crate) enum AtIdentifier {
    DID(DID),
    Handle(Handle)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Bytes(
    #[serde(rename = "$bytes")]
    pub(crate) Base64
);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Link(
    #[serde(rename = "$link")]
    pub(crate) CID
);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[serde(tag = "$type", rename = "blob")]
pub(crate) struct Blob {
    #[serde(rename = "ref")]
    pub(crate) link: Link,
    pub(crate) mime_type: String,
    pub(crate) size: u64
}
