//! Serde helpers for maps whose keys are not JSON-object-safe by default.
//!
//! `serde_json` requires object keys to be strings. Tuple keys such as
//! `(PlayerId, EntityId)` therefore need an explicit encoding.

#![allow(clippy::wildcard_imports)]

use std::collections::BTreeMap;
use std::fmt::Display;

use nexus_core::{EntityId, PlayerId};
use serde::de::{self, Deserializer, MapAccess, Visitor};
use serde::ser::{SerializeMap, Serializer};
use serde::{Deserialize, Serialize};

use crate::knowledge::KnowledgeSource;
use crate::player::ControlGrant;

const KEY_SEP: char = '\u{1f}';

fn encode_pair(left: impl Display, right: impl Display) -> String {
    format!("{left}{KEY_SEP}{right}")
}

fn decode_pair(key: &str) -> Option<(&str, &str)> {
    key.split_once(KEY_SEP)
}

fn parse_u64(raw: &str) -> Option<u64> {
    raw.parse().ok()
}

fn serialize_entity_recipe_map<S, V>(
    map: &BTreeMap<(EntityId, String), V>,
    serializer: S,
) -> Result<S::Ok, S::Error>
where
    S: Serializer,
    V: Serialize,
{
    let mut out = serializer.serialize_map(Some(map.len()))?;
    for ((entity_id, recipe_id), value) in map {
        out.serialize_entry(&encode_pair(entity_id.get(), recipe_id), value)?;
    }
    out.end()
}

fn deserialize_entity_recipe_map<'de, D, V>(
    deserializer: D,
) -> Result<BTreeMap<(EntityId, String), V>, D::Error>
where
    D: Deserializer<'de>,
    V: Deserialize<'de>,
{
    struct RecipeVisitor<V>(std::marker::PhantomData<V>);

    impl<'de, V> Visitor<'de> for RecipeVisitor<V>
    where
        V: Deserialize<'de>,
    {
        type Value = BTreeMap<(EntityId, String), V>;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("entity/recipe map with string keys")
        }

        fn visit_map<M>(self, mut access: M) -> Result<Self::Value, M::Error>
        where
            M: MapAccess<'de>,
        {
            let mut map = BTreeMap::new();
            while let Some((key, value)) = access.next_entry::<String, V>()? {
                let (entity_raw, recipe_id) = decode_pair(&key)
                    .ok_or_else(|| de::Error::custom("invalid entity/recipe map key encoding"))?;
                let entity_id = EntityId::new(
                    parse_u64(entity_raw)
                        .ok_or_else(|| de::Error::custom("invalid entity id in recipe map key"))?,
                );
                map.insert((entity_id, recipe_id.to_owned()), value);
            }
            Ok(map)
        }
    }

    deserializer.deserialize_map(RecipeVisitor(std::marker::PhantomData))
}

/// Serialize/deserialize `controls` with string keys `"player{SEP}entity"`.
pub mod controls {
    use super::*;

    pub fn serialize<S>(
        map: &BTreeMap<(PlayerId, EntityId), ControlGrant>,
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut out = serializer.serialize_map(Some(map.len()))?;
        for ((player_id, entity_id), grant) in map {
            out.serialize_entry(&encode_pair(player_id.get(), entity_id.get()), grant)?;
        }
        out.end()
    }

    pub fn deserialize<'de, D>(
        deserializer: D,
    ) -> Result<BTreeMap<(PlayerId, EntityId), ControlGrant>, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ControlsVisitor;

        impl<'de> Visitor<'de> for ControlsVisitor {
            type Value = BTreeMap<(PlayerId, EntityId), ControlGrant>;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("control map with string keys")
            }

            fn visit_map<M>(self, mut access: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'de>,
            {
                let mut map = BTreeMap::new();
                while let Some((key, grant)) = access.next_entry::<String, ControlGrant>()? {
                    let (player_raw, entity_raw) = decode_pair(&key)
                        .ok_or_else(|| de::Error::custom("invalid control map key encoding"))?;
                    let player_id = PlayerId::new(parse_u64(player_raw).ok_or_else(|| {
                        de::Error::custom("invalid player id in control map key")
                    })?);
                    let entity_id = EntityId::new(parse_u64(entity_raw).ok_or_else(|| {
                        de::Error::custom("invalid entity id in control map key")
                    })?);
                    map.insert((player_id, entity_id), grant);
                }
                Ok(map)
            }
        }

        deserializer.deserialize_map(ControlsVisitor)
    }
}

/// `(EntityId, recipe)` → [`KnowledgeSource`].
pub mod knowledge_source_map {
    use super::*;

    pub fn serialize<S>(
        map: &BTreeMap<(EntityId, String), KnowledgeSource>,
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serialize_entity_recipe_map(map, serializer)
    }

    pub fn deserialize<'de, D>(
        deserializer: D,
    ) -> Result<BTreeMap<(EntityId, String), KnowledgeSource>, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserialize_entity_recipe_map(deserializer)
    }
}

/// `(EntityId, recipe)` → practice count.
pub mod practice_counts_map {
    use super::*;

    pub fn serialize<S>(
        map: &BTreeMap<(EntityId, String), u32>,
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serialize_entity_recipe_map(map, serializer)
    }

    pub fn deserialize<'de, D>(
        deserializer: D,
    ) -> Result<BTreeMap<(EntityId, String), u32>, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserialize_entity_recipe_map(deserializer)
    }
}
