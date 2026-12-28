use core::fmt;
use std::ops;

use glam::IVec2;
use mlua::prelude::*;
use rbx_dom_weak::types::Vector2int16 as DomVector2int16;

use lune_utils::TableBuilder;

use crate::datatypes::util::int16_from;
use crate::exports::LuaExportsTable;

use super::super::*;

/**
    An implementation of the [Vector2int16](https://create.roblox.com/docs/reference/engine/datatypes/Vector2int16)
    Roblox datatype, backed by [`glam::IVec2`].

    This implements all documented properties, methods &
    constructors of the Vector2int16 class as of November 2026.
*/
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vector2int16(pub IVec2);

impl LuaExportsTable for Vector2int16 {
    const EXPORT_NAME: &'static str = "Vector2int16";

    fn create_exports_table(lua: Lua) -> LuaResult<LuaTable> {
        let vector2int16_new = |_: &Lua, (x, y): (Option<f64>, Option<f64>)| {
            Ok(Vector2int16(IVec2 {
                x: int16_from(x)?,
                y: int16_from(y)?,
            }))
        };

        TableBuilder::new(lua)?
            .with_function("new", vector2int16_new)?
            .build_readonly()
    }
}

impl LuaUserData for Vector2int16 {
    fn add_fields<F: LuaUserDataFields<Self>>(fields: &mut F) {
        fields.add_field_method_get("X", |_, this| Ok(this.0.x));
        fields.add_field_method_get("Y", |_, this| Ok(this.0.y));
    }

    fn add_methods<M: LuaUserDataMethods<Self>>(methods: &mut M) {
        methods.add_meta_method(LuaMetaMethod::Eq, userdata_impl_eq);
        methods.add_meta_method(LuaMetaMethod::ToString, userdata_impl_to_string);
        methods.add_meta_method(LuaMetaMethod::Unm, userdata_impl_unm);
        methods.add_meta_method(LuaMetaMethod::Add, userdata_impl_add);
        methods.add_meta_method(LuaMetaMethod::Sub, userdata_impl_sub);
        methods.add_meta_function(LuaMetaMethod::Mul, userdata_impl_mul_i32::<Self>);
        methods.add_meta_function(LuaMetaMethod::Div, userdata_impl_scalar_div_i32::<Self>);
    }
}

impl fmt::Display for Vector2int16 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}, {}", self.0.x, self.0.y)
    }
}

impl Vector2int16 {
    fn wrapped(v: IVec2) -> Self {
        Self(v.as_i16vec2().as_ivec2())
    }
}

impl ops::Neg for Vector2int16 {
    type Output = Self;
    fn neg(self) -> Self::Output {
        Self::wrapped(-self.0)
    }
}

impl ops::Add for Vector2int16 {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self::wrapped(self.0 + rhs.0)
    }
}

impl ops::Sub for Vector2int16 {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        Self::wrapped(self.0 - rhs.0)
    }
}

impl ops::Mul for Vector2int16 {
    type Output = Vector2int16;
    fn mul(self, rhs: Self) -> Self::Output {
        Self::wrapped(self.0 * rhs.0)
    }
}

impl ops::Mul<i32> for Vector2int16 {
    type Output = Vector2int16;
    fn mul(self, rhs: i32) -> Self::Output {
        Self::wrapped(self.0 * i32::from(rhs as i16))
    }
}

impl ops::Div for Vector2int16 {
    type Output = Vector2int16;
    fn div(self, rhs: Self) -> Self::Output {
        Self::wrapped(self.0 / rhs.0)
    }
}

impl ops::Div<i32> for Vector2int16 {
    type Output = Vector2int16;
    fn div(self, rhs: i32) -> Self::Output {
        Self::wrapped(self.0 / rhs)
    }
}

impl CheckedDiv for Vector2int16 {
    type Output = Vector2int16;
    fn checked_div(self, rhs: Self) -> Option<Self::Output> {
        if rhs.0.cmpeq(IVec2::ZERO).any() {
            None
        } else {
            Some(self / rhs)
        }
    }
}

impl CheckedDiv<i32> for Vector2int16 {
    type Output = Vector2int16;
    fn checked_div(self, rhs: i32) -> Option<Self::Output> {
        if rhs == 0 { None } else { Some(self / rhs) }
    }
}

impl FromScalar for Vector2int16 {
    fn from_scalar(scalar: f64) -> Self {
        Self::wrapped(IVec2::splat(scalar as i32))
    }
}

impl From<DomVector2int16> for Vector2int16 {
    fn from(v: DomVector2int16) -> Self {
        Vector2int16(IVec2 {
            x: v.x.clamp(i16::MIN, i16::MAX) as i32,
            y: v.y.clamp(i16::MIN, i16::MAX) as i32,
        })
    }
}

impl From<Vector2int16> for DomVector2int16 {
    fn from(v: Vector2int16) -> Self {
        DomVector2int16 {
            x: v.0.x.clamp(i16::MIN as i32, i16::MAX as i32) as i16,
            y: v.0.y.clamp(i16::MIN as i32, i16::MAX as i32) as i16,
        }
    }
}
