use std::rc::Rc;
pub use purust_core::SharedRecord as STObject;

fn purust_object_st_action(
    action: impl Fn() -> crate::UnknownType + 'static,
) -> crate::UnknownType {
    crate::Value::Func1(purust_core::Func1::Shared(Rc::new(move |_| action())))
}

#[inline]
fn purust_object_st_handle(object: Rc<STObject>) -> crate::UnknownType {
    // Generated consumers downcast the native Rc<STObject>, not STObject itself.
    crate::Value::Class(Rc::new(object))
}

#[inline]
pub fn Foreign_Object_ST_new_now() -> crate::UnknownType {
    purust_object_st_handle(Rc::new(STObject::empty()))
}

pub fn Foreign_Object_ST_new() -> crate::UnknownType {
    crate::Value::Func1(purust_core::Func1::Static(|_| Foreign_Object_ST_new_now()))
}

#[inline]
pub fn Foreign_Object_ST_poke_now(
    key: String,
    value: crate::UnknownType,
    object: Rc<STObject>,
) -> crate::UnknownType {
    let previous = object.insert(key, value);
    drop(previous);
    purust_object_st_handle(object)
}

pub fn Foreign_Object_ST_poke(
    key: String,
    value: crate::UnknownType,
    object: Rc<STObject>,
) -> crate::UnknownType {
    purust_object_st_action(move || {
        Foreign_Object_ST_poke_now(key.clone(), value.clone(), object.clone())
    })
}

#[inline]
pub fn Foreign_Object_ST_delete_now(key: String, object: Rc<STObject>) -> crate::UnknownType {
    let previous = object.remove(&key);
    drop(previous);
    purust_object_st_handle(object)
}

pub fn Foreign_Object_ST_delete(key: String, object: Rc<STObject>) -> crate::UnknownType {
    purust_object_st_action(move || Foreign_Object_ST_delete_now(key.clone(), object.clone()))
}

#[inline]
pub fn Foreign_Object_ST_peekImpl_now(
    just: purust_core::Func1<crate::UnknownType, crate::UnknownType>,
    nothing: crate::UnknownType,
    key: String,
    object: Rc<STObject>,
) -> crate::UnknownType {
    let value = object.get(&key);
    match value {
        Some(value) => just(value),
        None => nothing,
    }
}

pub fn Foreign_Object_ST_peekImpl(
    just: purust_core::Func1<crate::UnknownType, crate::UnknownType>,
    nothing: crate::UnknownType,
    key: String,
    object: Rc<STObject>,
) -> crate::UnknownType {
    purust_object_st_action(move || {
        Foreign_Object_ST_peekImpl_now(just.clone(), nothing.clone(), key.clone(), object.clone())
    })
}
