use std::rc::Rc;

// Both sides of _copyST use the same native type and Value handle boxing.
pub use Purs_Foreign_Object_ST::STObject as Object;

fn purust_object_function(
    function: impl Fn(crate::UnknownType) -> crate::UnknownType + 'static,
) -> crate::UnknownType {
    crate::Value::Func1(purust_core::Func1::Shared(Rc::new(function)))
}

#[inline]
pub fn Foreign_Object_empty() -> Rc<Object> {
    Rc::new(Object::empty())
}

#[inline]
pub fn Foreign_Object__copyST_now(value: crate::UnknownType) -> crate::UnknownType {
    let object = value.unwrap_class::<Rc<Object>>();
    crate::Value::Class(Rc::new(Rc::new(object.snapshot())))
}

pub fn Foreign_Object__copyST(value: crate::UnknownType) -> crate::UnknownType {
    let object = value.unwrap_class::<Rc<Object>>().clone();
    purust_object_function(move |_| {
        // Read and copy at action execution, with a fresh map on every replay.
        crate::Value::Class(Rc::new(Rc::new(object.snapshot())))
    })
}

#[inline]
pub fn Foreign_Object_runST(action: crate::UnknownType) -> Rc<Object> {
    action.unwrap_func1()(crate::Value::Unit)
        .unwrap_class::<Rc<Object>>()
        .clone()
}

#[inline]
pub fn Foreign_Object__lookup() -> crate::UnknownType {
    // The generated ABI unrolls the Fn4 application and dispatches statically:
    // a plain function avoids rebuilding a curried closure chain per lookup.
    // This native map reads own entries; it does not emulate JS prototypes.
    crate::Value::Func4(purust_core::Func4::Static(|nothing, just, key, object| {
        let obj = object.unwrap_class::<Rc<Object>>();
        let found = if let crate::Value::String(ref k) = key.resolve() {
            obj.get(k.as_str())
        } else {
            let k = key.into_string();
            obj.get(k.as_str())
        };
        match found {
            Some(value) => just.unwrap_func1()(value),
            None => nothing,
        }
    }))
}

#[inline]
pub fn Foreign_Object__mapWithKey() -> crate::UnknownType {
    crate::Value::Func2(purust_core::Func2::Static(|object, callback| {
        let obj = object.unwrap_class::<Rc<Object>>();
        let has_arr_idx = obj.has_array_index();
        let entries = obj.entries_shared();
        let cb = callback.unwrap_func2();
        let mut mapped = Vec::with_capacity(entries.len());
        for (key, value) in entries {
            let result = cb(crate::Value::String(key.to_string()), value);
            mapped.push((key, result));
        }
        let fields = purust_core::RecordFields::from_unique_shared(mapped, has_arr_idx);
        crate::Value::Class(Rc::new(Rc::new(Object::from_fields(fields))))
    }))
}

pub fn Foreign_Object_toArrayWithKey(
    callback: purust_core::Func2<String, crate::UnknownType, crate::UnknownType>,
    object: Rc<Object>,
) -> crate::UnknownType {
    // SharedRecord enumerates own keys in JS order. Keep the initial keys, but
    // read each value just before its callback: callbacks may update/delete a
    // later entry. Never hold a record lock while invoking user code.
    let keys = object.keys_shared();
    let mut result = Vec::with_capacity(keys.len());
    for key in keys {
        if let Some(value) = object.get(&key) {
            result.push(callback(key.to_string(), value));
        }
    }
    purust_core::mk_array(result)
}

pub fn Foreign_Object__foldM(
    bind: purust_core::Func2<
        crate::UnknownType,
        purust_core::Func1<crate::UnknownType, crate::UnknownType>,
        crate::UnknownType,
    >,
    callback: purust_core::Func3<
        crate::UnknownType,
        String,
        crate::UnknownType,
        crate::UnknownType,
    >,
    initial: crate::UnknownType,
    object: Rc<Object>,
) -> crate::UnknownType {
    let keys = object.keys_shared();
    let mut result = initial;
    for key in keys {
        // An eager bind may have deleted a later key during enumeration.
        if object.get(&key).is_none() {
            continue;
        }
        let object = object.clone();
        let callback = callback.clone();
        result = bind(result, purust_core::Func1::Shared(Rc::new(move |accumulator| {
            // Match g(k): read at continuation execution, not fold construction.
            // A property deleted after construction is JS undefined, not skipped.
            let value = object.get(&key).unwrap_or(crate::Value::Unit);
            callback(accumulator, key.to_string(), value)
        })));
    }
    result
}

#[inline]
pub fn Foreign_Object_size(object: Rc<Object>) -> i64 {
    object.len() as i64
}

pub fn Foreign_Object_keys(object: Rc<Object>) -> crate::UnknownType {
    let keys = object
        .keys_shared()
        .into_iter()
        .map(|key| crate::Value::String(key.to_string()))
        .collect();
    purust_core::mk_array(keys)
}

pub fn Foreign_Object_all(
    predicate: purust_core::Func2<String, crate::UnknownType, bool>,
    object: Rc<Object>,
) -> bool {
    // Snapshot the keys first: the predicate may update the object.
    for key in object.keys_shared() {
        if let Some(value) = object.get(&key) {
            if !predicate(key.to_string(), value) {
                return false;
            }
        }
    }
    true
}

#[inline]
pub fn Foreign_Object__fmapObject() -> crate::UnknownType {
    crate::Value::Func2(purust_core::Func2::Static(|object, callback| {
        let obj = object.unwrap_class::<Rc<Object>>();
        let callback = callback.unwrap_func1();
        let mapped = obj.map_entries(|_k, v| callback(v.clone()));
        crate::Value::Class(Rc::new(Rc::new(mapped)))
    }))
}

#[inline]
pub fn Foreign_Object__foldSCObject() -> crate::UnknownType {
    crate::Value::Func4(purust_core::Func4::Static(|object, initial, step, from_maybe| {
        let obj = object.unwrap_class::<Rc<Object>>();
        let step = step.unwrap_func3();
        let from_maybe = from_maybe.unwrap_func2();
        let mut acc = initial;
        for (key, value) in obj.entries_shared() {
            let maybe = step(acc.clone(), crate::Value::String(key.to_string()), value);
            // `fromMaybe null` marks the early exit, like the JS FFI.
            let next = from_maybe(acc.clone(), maybe);
            if matches!(next.resolve(), crate::Value::Null) {
                return acc;
            }
            acc = next;
        }
        acc
    }))
}

#[inline]
pub fn Foreign_Object__lookupST() -> crate::UnknownType {
    crate::Value::Func4(purust_core::Func4::Static(|nothing, just, key, object| {
        let obj = object.unwrap_class::<Rc<Purs_Foreign_Object_ST::STObject>>().clone();
        let key_str = key.into_string();
        purust_object_function(move |_| match obj.get(&key_str) {
            Some(value) => just.unwrap_func1()(value),
            None => nothing.clone(),
        })
    }))
}

// Fast native helpers for pure Foreign.Object bulk operations (preserving exact
// JS own-property order and left-biased union semantics).
#[inline]
pub fn Foreign_Object_insert_fast(
    key: String,
    value: crate::UnknownType,
    mut object: Rc<Object>,
) -> Rc<Object> {
    if let Some(unique) = Rc::get_mut(&mut object) {
        unique.insert(key, value);
        return object;
    }
    let mut fields = object.snapshot_fields();
    fields.insert(key, value);
    Rc::new(Object::from_fields(fields))
}

#[inline]
pub fn Foreign_Object_delete_fast(key: String, mut object: Rc<Object>) -> Rc<Object> {
    if let Some(unique) = Rc::get_mut(&mut object) {
        unique.remove(&key);
        return object;
    }
    let mut fields = object.snapshot_fields();
    fields.remove(&key);
    Rc::new(Object::from_fields(fields))
}

#[inline]
pub fn Foreign_Object_lookup_opt(
    key: String,
    object: Rc<Object>,
) -> Option<crate::UnknownType> {
    object.get(&key)
}

#[inline]
pub fn Foreign_Object_member_fast(key: String, object: Rc<Object>) -> bool {
    object.get(&key).is_some()
}

#[inline]
pub fn Foreign_Object_union_fast(left: Rc<Object>, mut right: Rc<Object>) -> Rc<Object> {
    if Rc::ptr_eq(&left, &right) {
        return right;
    }
    if let Some(unique_right) = Rc::get_mut(&mut right) {
        left.extend_into_mut(unique_right);
        return right;
    }
    Rc::new(left.union_with(&right))
}

#[inline]
pub fn Foreign_Object_unionWith_fast(
    combine: purust_core::Func2<crate::UnknownType, crate::UnknownType, crate::UnknownType>,
    left: Rc<Object>,
    right: Rc<Object>,
) -> Rc<Object> {
    let mut fields = right.snapshot_fields();
    for (k, v1) in left.entries_shared() {
        let v = match right.get(&k) {
            Some(v2) => combine(v1, v2),
            None => v1,
        };
        fields.insert_shared(k, v);
    }
    Rc::new(Object::from_fields(fields))
}

#[inline]
pub fn Foreign_Object_map_fast(
    callback: purust_core::Func1<crate::UnknownType, crate::UnknownType>,
    object: Rc<Object>,
) -> Rc<Object> {
    Rc::new(object.map_entries(|_k, v| callback(v.clone())))
}

#[inline]
pub fn Foreign_Object_filterWithKey_fast(
    predicate: purust_core::Func2<String, crate::UnknownType, bool>,
    object: Rc<Object>,
) -> Rc<Object> {
    Rc::new(object.filter_entries(|k, v| predicate(k.to_string(), v.clone())))
}

#[inline]
pub fn Foreign_Object_filter_fast(
    predicate: purust_core::Func1<crate::UnknownType, bool>,
    object: Rc<Object>,
) -> Rc<Object> {
    Rc::new(object.filter_entries(|_k, v| predicate(v.clone())))
}

#[inline]
pub fn Foreign_Object_fold_fast(
    callback: purust_core::Func3<crate::UnknownType, String, crate::UnknownType, crate::UnknownType>,
    initial: crate::UnknownType,
    object: Rc<Object>,
) -> crate::UnknownType {
    object.fold_entries(initial, |acc, k, v| callback(acc, k.to_string(), v.clone()))
}
