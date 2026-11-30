use core::fmt;

use mlua::prelude::*;
use rbx_dom_weak::types::{
    NumberSequence as DomNumberSequence, NumberSequenceKeypoint as DomNumberSequenceKeypoint,
};

use lune_utils::TableBuilder;

use crate::datatypes::util::validate_sequence_times;
use crate::exports::LuaExportsTable;

use super::{super::*, NumberSequenceKeypoint};

/**
    An implementation of the [NumberSequence](https://create.roblox.com/docs/reference/engine/datatypes/NumberSequence) Roblox datatype.

    This implements all documented properties, methods & constructors of the `NumberSequence` class as of November 2026.
*/
#[derive(Debug, Clone, PartialEq)]
pub struct NumberSequence {
    pub(crate) keypoints: Vec<NumberSequenceKeypoint>,
}

impl LuaExportsTable for NumberSequence {
    const EXPORT_NAME: &'static str = "NumberSequence";

    fn create_exports_table(lua: Lua) -> LuaResult<LuaTable> {
        type ArgsValue = f32;
        type ArgsValues = (f32, f32);
        type ArgsKeypoints = Vec<LuaUserDataRef<NumberSequenceKeypoint>>;

        let number_sequence_new = |lua: &Lua, args: LuaMultiValue| {
            // Try two-arg first: NumberSequence.new(start, end)
            // Must come before single-arg because from_lua_multi for a single
            // number succeeds even when multiple args are passed (ignoring extras).
            if let Ok((v0, v1)) = ArgsValues::from_lua_multi(args.clone(), lua) {
                Ok(NumberSequence {
                    keypoints: vec![
                        NumberSequenceKeypoint {
                            time: 0.0,
                            value: v0,
                            envelope: 0.0,
                        },
                        NumberSequenceKeypoint {
                            time: 1.0,
                            value: v1,
                            envelope: 0.0,
                        },
                    ],
                })
            } else if let Ok(value) = ArgsValue::from_lua_multi(args.clone(), lua) {
                // Single-arg: NumberSequence.new(value) — uniform value
                Ok(NumberSequence {
                    keypoints: vec![
                        NumberSequenceKeypoint {
                            time: 0.0,
                            value,
                            envelope: 0.0,
                        },
                        NumberSequenceKeypoint {
                            time: 1.0,
                            value,
                            envelope: 0.0,
                        },
                    ],
                })
            } else if let Ok(keypoints) = ArgsKeypoints::from_lua_multi(args, lua) {
                let times = keypoints.iter().map(|k| k.time).collect::<Vec<_>>();
                validate_sequence_times("NumberSequence", &times)?;
                Ok(NumberSequence {
                    keypoints: keypoints.iter().map(|k| **k).collect(),
                })
            } else {
                // FUTURE: Better error message here using given arg types
                Err(LuaError::RuntimeError(
                    "Invalid arguments to constructor".to_string(),
                ))
            }
        };

        TableBuilder::new(lua)?
            .with_function("new", number_sequence_new)?
            .build_readonly()
    }
}

impl LuaUserData for NumberSequence {
    fn add_fields<F: LuaUserDataFields<Self>>(fields: &mut F) {
        fields.add_field_method_get("Keypoints", |_, this| Ok(this.keypoints.clone()));
    }

    fn add_methods<M: LuaUserDataMethods<Self>>(methods: &mut M) {
        methods.add_meta_method(LuaMetaMethod::Eq, userdata_impl_eq);
        methods.add_meta_method(LuaMetaMethod::ToString, userdata_impl_to_string);
    }
}

impl fmt::Display for NumberSequence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, keypoint) in self.keypoints.iter().enumerate() {
            if index < self.keypoints.len() - 1 {
                write!(f, "{keypoint}, ")?;
            } else {
                write!(f, "{keypoint}")?;
            }
        }
        Ok(())
    }
}

impl From<DomNumberSequence> for NumberSequence {
    fn from(v: DomNumberSequence) -> Self {
        Self {
            keypoints: v
                .keypoints
                .iter()
                .copied()
                .map(NumberSequenceKeypoint::from)
                .collect(),
        }
    }
}

impl From<NumberSequence> for DomNumberSequence {
    fn from(v: NumberSequence) -> Self {
        Self {
            keypoints: v
                .keypoints
                .iter()
                .copied()
                .map(DomNumberSequenceKeypoint::from)
                .collect(),
        }
    }
}
