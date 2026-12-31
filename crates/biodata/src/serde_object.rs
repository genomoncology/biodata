//! Keep record boundaries map-only while retaining derived field checks.
#[cfg(feature = "serde")]
use std::{fmt, marker::PhantomData};

#[cfg(feature = "serde")]
pub(crate) fn deserialize<'de, T, D>(deserializer: D) -> Result<T, D::Error>
where
    T: serde::Deserialize<'de>,
    D: serde::Deserializer<'de>,
{
    if !deserializer.is_human_readable() {
        return T::deserialize(deserializer);
    }
    struct Object<T>(PhantomData<T>);
    impl<'de, T: serde::Deserialize<'de>> serde::de::Visitor<'de> for Object<T> {
        type Value = T;
        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("an object")
        }
        fn visit_map<M: serde::de::MapAccess<'de>>(self, map: M) -> Result<T, M::Error> {
            T::deserialize(serde::de::value::MapAccessDeserializer::new(map))
        }
    }
    deserializer.deserialize_map(Object(PhantomData))
}

#[cfg(feature = "serde")]
macro_rules! object_deserialize {
    ($value:ty, $fields:ty) => {
        #[cfg(feature = "serde")]
        impl<'de> serde::Deserialize<'de> for $value {
            fn deserialize<D: serde::Deserializer<'de>>(
                deserializer: D,
            ) -> std::result::Result<Self, D::Error> {
                let fields = crate::serde_object::deserialize::<$fields, D>(deserializer)?;
                Self::try_from(fields).map_err(serde::de::Error::custom)
            }
        }
    };
}
#[cfg(feature = "serde")]
pub(crate) use object_deserialize;

// Keep the public enum and its private field helper on one declaration.
macro_rules! object_enum {
    ($helper:ident, $tag:literal, $content:literal, $rename:literal;
     $(#[$meta:meta])* $visibility:vis enum $name:ident {
        $($(#[$variant_meta:meta])* $variant:ident($payload:ty)),* $(,)?
    }) => {
        $(#[$meta])* $visibility enum $name {
            $($(#[$variant_meta])* $variant($payload)),*
        }
        #[cfg(feature = "serde")]
        #[derive(serde::Deserialize)]
        #[serde(tag = $tag, content = $content, rename_all = $rename)]
        enum $helper {
            $($(#[$variant_meta])* $variant($payload)),*
        }
        #[cfg(feature = "serde")]
        impl From<$helper> for $name {
            fn from(fields: $helper) -> Self {
                match fields { $($helper::$variant(value) => Self::$variant(value)),* }
            }
        }
        #[cfg(feature = "serde")]
        crate::serde_object::object_deserialize!($name, $helper);
    };
}
pub(crate) use object_enum;

// Declare fields once for the public value and its derived reader. All serde
// attributes apply to both, and non-human-readable readers retain their layout.
macro_rules! object_record {
    (frozen $($record:tt)*) => {
        crate::serde_object::object_record!(@define [] $($record)*);
    };
    (custom $($record:tt)*) => {
        crate::serde_object::object_record!(@grow [] $($record)*);
    };
    (@grow [$($derive:tt)*] $($record:tt)*) => {
        crate::serde_object::object_record!(@define [#[non_exhaustive] $($derive)*] $($record)*);
    };
    (@fields $record:tt $generics:tt $required:tt [$($optional:tt)*];
        $(#[$attr:meta])* $vis:vis $field:ident: Option<$ty:ty>, $($rest:tt)*
    ) => {
        crate::serde_object::object_record!(@fields $record $generics $required
            [$($optional)* $field: None,]; $($rest)*);
    };
    (@fields $record:tt $generics:tt $required:tt $optional:tt;
        $(#$attr:tt)* $vis:vis $field:ident: $ty:ty, $($rest:tt)*
    ) => {
        crate::serde_object::object_record!(@default $record $generics $required $optional;
            [$field: $ty] [$($attr)*] $($rest)*);
    };
    // A defaulted wire field (such as an omitted list) is optional even when
    // it is represented by a non-Option Rust type.
    (@default $record:tt $generics:tt $required:tt [$($optional:tt)*];
        [$field:ident: $ty:ty] [[cfg_attr(feature = "serde", serde(default $(, $arg:meta)*))] $($attrs:tt)*]
        $($rest:tt)*
    ) => {
        crate::serde_object::object_record!(@fields $record $generics $required
            [$($optional)* $field: Default::default(),]; $($rest)*);
    };
    (@default $record:tt $generics:tt $required:tt $optional:tt;
        $field:tt [$attr:tt $($attrs:tt)*] $($rest:tt)*
    ) => {
        crate::serde_object::object_record!(@default $record $generics $required $optional;
            $field [$($attrs)*] $($rest)*);
    };
    (@default $record:tt $generics:tt [$($required:tt)*] $optional:tt;
        [$field:ident: $ty:ty] [] $($rest:tt)*
    ) => {
        crate::serde_object::object_record!(@fields $record $generics
            [$($required)* $field: $ty,] $optional; $($rest)*);
    };
    (@fields [$($record:tt)*] $generics:tt [] $optional:tt;) => {
        crate::serde_object::object_record!(@grow [#[derive(Default)]] $($record)*);
    };
    (@fields [$($record:tt)*] [$name:ident $([$($generic:ident),*])?]
        [$($field:ident: $ty:ty,)+] [$($optional:tt)*];
    ) => {
        crate::serde_object::object_record!(@grow [] $($record)*);
        impl $(<$($generic),*>)? $name $(<$($generic),*>)? {
            crate::serde_object::object_record!(@new [$($field: $ty,)+] [$($optional)*]);
        }
    };
    (@new [$a:ident: $at:ty, $b:ident: $bt:ty, $c:ident: $ct:ty, $d:ident: $dt:ty,
        $e:ident: $et:ty, $f:ident: $ft:ty, $g:ident: $gt:ty, $h:ident: $ht:ty, $($rest:tt)*] $optional:tt
    ) => {
        crate::serde_object::object_record!(@new_with
            [#[expect(clippy::too_many_arguments, reason = "each argument is a required source field")]]
            [$a: $at, $b: $bt, $c: $ct, $d: $dt, $e: $et, $f: $ft, $g: $gt, $h: $ht, $($rest)*] $optional);
    };
    (@new $required:tt $optional:tt) => {
        crate::serde_object::object_record!(@new_with [] $required $optional);
    };
    (@new_with [$($attr:tt)*] [$($field:ident: $ty:ty,)+] [$($optional:tt)*]) => {
        $($attr)*
        /// Construct the record with its required fields.
        pub fn new($($field: $ty),+) -> Self {
            Self { $($field,)+ $($optional)* }
        }
    };
    ($(#[$meta:meta])* $visibility:vis struct $name:ident
     $(<$($generic:ident $(= $default:ty)?),*>)? { $($fields:tt)* }
    ) => {
        crate::serde_object::object_record!(@fields
            [$(#[$meta])* $visibility struct $name $(<$($generic $(= $default)?),*>)? { $($fields)* }]
            [$name $([$($generic),*])?] [] []; $($fields)*);
    };
    (@define [$($public_attr:tt)*] $(#[$meta:meta])* $visibility:vis struct $name:ident
     $(<$($generic:ident $(: $bound:path)? $(= $default:ty)?),*>)? {
        $($(#[$field_meta:meta])* $field_visibility:vis $field:ident: $ty:ty),* $(,)?
    }) => {
        $($public_attr)*
        $(#[$meta])* $visibility struct $name $(<$($generic $(= $default)?),*>)? {
            $($(#[$field_meta])* $field_visibility $field: $ty),*
        }
        #[cfg(feature = "serde")]
        impl<'de $(, $($generic: serde::Deserialize<'de> $(+ $bound)?),*)?> serde::Deserialize<'de>
            for $name $(<$($generic),*>)? {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
                $(#[$meta])*
                #[derive(serde::Deserialize)]
                struct $name $(<$($generic $(= $default)?),*>)? {
                    $($(#[$field_meta])* $field_visibility $field: $ty),*
                }
                let fields = crate::serde_object::deserialize::<$name $(<$($generic),*>)?, D>(deserializer)?;
                Ok(Self { $($field: fields.$field),* })
            }
        }
    };
}
pub(crate) use object_record;
