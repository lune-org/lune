use mlua::prelude::*;

use rbx_dom_weak::types::Variant as DomValue;

use crate::instance::{Instance, base::instance_property_get, instance_to_lua};

use super::instance::class_is_a;

/**
    Adds a getter for a field that only exists on instances of the given class.

    For instances of any other class, the field falls back to normal
    property lookup, so that a property with the same name on another class,
    or a child with the same name, can still be read.
*/
pub(crate) fn add_class_restricted_getter<F: LuaUserDataFields<Instance>, R, G>(
    fields: &mut F,
    class_name: &'static str,
    field_name: &'static str,
    field_getter: G,
) where
    R: IntoLua,
    G: 'static + Fn(&Lua, &Instance) -> LuaResult<R>,
{
    fields.add_field_function_get(field_name, move |lua, this_ud| {
        let this = *this_ud.borrow::<Instance>()?;
        if class_is_a(this.get_class_name(), class_name).unwrap_or(false) {
            field_getter(lua, &this)?.into_lua(lua)
        } else {
            instance_property_get(lua, this, &this_ud, field_name.to_string())
        }
    });
}

#[allow(dead_code)]
pub(crate) fn add_class_restricted_setter<F: LuaUserDataFields<Instance>, A, G>(
    fields: &mut F,
    class_name: &'static str,
    field_name: &'static str,
    field_getter: G,
) where
    A: FromLua,
    G: 'static + Fn(&Lua, &Instance, A) -> LuaResult<()>,
{
    fields.add_field_method_set(field_name, move |lua, this, value| {
        if class_is_a(this.get_class_name(), class_name).unwrap_or(false) {
            field_getter(lua, this, value)
        } else {
            Err(LuaError::RuntimeError(format!(
                "{field_name} is not a valid member of {class_name}",
            )))
        }
    });
}

pub(crate) fn add_class_restricted_method<M: LuaUserDataMethods<Instance>, A, R, F>(
    methods: &mut M,
    class_name: &'static str,
    method_name: &'static str,
    method: F,
) where
    A: FromLuaMulti,
    R: IntoLuaMulti,
    F: 'static + Fn(&Lua, &Instance, A) -> LuaResult<R>,
{
    methods.add_method(method_name, move |lua, this, args| {
        if class_is_a(this.get_class_name(), class_name).unwrap_or(false) {
            method(lua, this, args)
        } else {
            Err(LuaError::RuntimeError(format!(
                "{method_name} is not a valid member of {class_name}",
            )))
        }
    });
}

pub(crate) fn add_class_restricted_method_mut<M: LuaUserDataMethods<Instance>, A, R, F>(
    methods: &mut M,
    class_name: &'static str,
    method_name: &'static str,
    method: F,
) where
    A: FromLuaMulti,
    R: IntoLuaMulti,
    F: 'static + Fn(&Lua, &mut Instance, A) -> LuaResult<R>,
{
    methods.add_method_mut(method_name, move |lua, this, args| {
        if class_is_a(this.get_class_name(), class_name).unwrap_or(false) {
            method(lua, this, args)
        } else {
            Err(LuaError::RuntimeError(format!(
                "{method_name} is not a valid member of {class_name}",
            )))
        }
    });
}

/**
    Gets or creates the instance child with the given reference prop name and class name.

    Note that the class name here must be an exact match, it is not checked using `IsA`.

    The instance may be in one of several states but this function will guarantee that the
    property reference is correct and that the instance exists after it has been called:

    1. Instance exists as property ref - just return it
    2. Instance exists under workspace but not as a property ref - save it and return it
    3. Instance does not exist - create it, save it, then return it
*/
pub(crate) fn get_or_create_property_ref_instance(
    lua: &Lua,
    this: &Instance,
    prop_name: &'static str,
    class_name: &'static str,
) -> LuaResult<LuaValue> {
    let inst = if let Some(DomValue::Ref(inst_ref)) = this.get_property(prop_name)
        && let Some(inst) = Instance::new_opt(this.dom_id, inst_ref)
    {
        inst
    } else if let Some(inst) = this.find_child(|child| child.class == class_name) {
        this.set_property(prop_name, DomValue::Ref(inst.dom_ref));
        inst
    } else {
        // Create the child directly inside this instance's dom so that
        // parenting it below stays within the dom (no cross-dom transfer).
        let inst = Instance::new_in_dom(this.dom_id, class_name);
        inst.set_parent(Some(*this));
        this.set_property(prop_name, DomValue::Ref(inst.dom_ref));
        inst
    };
    instance_to_lua(lua, inst)
}
