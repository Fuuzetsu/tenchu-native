use super::{Kind, Rule};
use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{Error, SeqAccess, Visitor},
};

impl Serialize for Rule {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if !serializer.is_human_readable()
            && matches!(self.kind, Kind::Body) != self.region.is_some()
        {
            return Err(serde::ser::Error::custom(
                "Only body motion has a checkpoint region",
            ));
        }
        Rule::serialize(self, serializer)
    }
}

impl<'de> Deserialize<'de> for Rule {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        if deserializer.is_human_readable() {
            Rule::deserialize(deserializer)
        } else {
            deserializer.deserialize_tuple(9, BinaryRule)
        }
    }
}

struct BinaryRule;

impl<'de> Visitor<'de> for BinaryRule {
    type Value = Rule;

    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("a saved secondary-motion rule")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut fields: A) -> Result<Rule, A::Error> {
        macro_rules! field {
            ($index:expr) => {
                fields
                    .next_element()?
                    .ok_or_else(|| A::Error::invalid_length($index, &self))?
            };
        }
        let kind = field!(0);
        let axis = field!(1);
        let start = field!(2);
        let end = field!(3);
        let anchor = field!(4);
        let limit = field!(5);
        let absolute = field!(6);
        let materials = field!(7);
        // Published hair/cloth/equipment rules have eight positional fields.
        // The new Body variant is the only one that writes a region after them.
        let region = if matches!(kind, Kind::Body) {
            let region: Option<super::Region> = field!(8);
            Some(region.ok_or_else(|| A::Error::custom("Missing body motion region"))?)
        } else {
            None
        };
        Ok(Rule {
            kind,
            axis,
            start,
            end,
            anchor,
            limit,
            absolute,
            materials,
            region,
        })
    }
}
