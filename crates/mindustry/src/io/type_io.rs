//! Mirrors `mindustry.io.TypeIO` — the portable subset.
//!
//! Ported: the object type tags and read/write for null, int, long, float,
//! double, string, content, boolean, byte arrays, int arrays, object arrays,
//! `Vec2`/`Vec2[]` and teams. Also `writeString`/`readString`,
//! `writeBytes`/`readBytes`, `writeInts`/`readInts`.
//!
//! TODO (need types that do not exist yet): `Point2`, `TechNode`, `Building`/
//! `BuildingBox`, `LAccess`, `UnitCommand`, `UnitBox`/`Unit`, `Seq`.
//!
//! Content lookups take an explicit [`ContentLoader`] (there is no global
//! `Vars.content`); pass `None` to write content as null.

use arc::math::geom::{Point2, Vec2};
use arc::util::io::{Reads, Writes};

use crate::ctype::{Content, ContentLoader, ContentType};
use crate::entities::Unit;
use crate::game::Team;

/// Possible types of written objects (Java `TypeIO` constants).
pub mod object_type {
    pub const NULL: u8 = 0;
    pub const INTEGER: u8 = 1;
    pub const LONG: u8 = 2;
    pub const FLOAT: u8 = 3;
    pub const STRING: u8 = 4;
    pub const CONTENT: u8 = 5;
    pub const INT_SEQ: u8 = 6;
    pub const POINT2: u8 = 7;
    pub const POINT2_ARRAY: u8 = 8;
    pub const TECH_NODE: u8 = 9;
    pub const BOOLEAN: u8 = 10;
    pub const DOUBLE: u8 = 11;
    pub const BUILDING: u8 = 12;
    pub const L_ACCESS: u8 = 13;
    pub const BYTE_ARRAY: u8 = 14;
    pub const LEGACY: u8 = 15;
    pub const BOOLEAN_ARRAY: u8 = 16;
    pub const UNIT: u8 = 17;
    pub const VEC2_ARRAY: u8 = 18;
    pub const VEC2: u8 = 19;
    pub const TEAM: u8 = 20;
    pub const INT_ARRAY: u8 = 21;
    pub const OBJECT_ARRAY: u8 = 22;
    pub const UNIT_COMMAND: u8 = 23;
}

/// A value that can be written by [`TypeIO::write_object`].
#[derive(Clone, Debug, PartialEq)]
pub enum ObjectValue {
    Null,
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    Str(String),
    /// Content, written as `(content type ordinal, id)`.
    Content {
        kind: ContentType,
        id: i16,
    },
    Bool(bool),
    Bytes(Vec<u8>),
    Ints(Vec<i32>),
    Bools(Vec<bool>),
    Vec2(Vec2),
    Vec2s(Vec<Vec2>),
    Point2(Point2),
    Point2s(Vec<Point2>),
    /// Team id (`Team.id`).
    Team(i32),
    /// Entity id for a unit.
    Unit(i32),
    Objects(Vec<ObjectValue>),
}

const MAX_ARRAY_SIZE: usize = 1000;
const MAX_BYTE_ARRAY_SIZE: usize = 40_000;

/// Mirrors `mindustry.io.TypeIO`.
pub struct TypeIO;

impl TypeIO {
    /// Write an object, prepending its object type tag.
    pub fn write_object(write: &mut Writes, object: &ObjectValue) {
        match object {
            ObjectValue::Null => write.b(object_type::NULL as i32),
            ObjectValue::Int(v) => {
                write.b(object_type::INTEGER as i32);
                write.i(*v);
            }
            ObjectValue::Long(v) => {
                write.b(object_type::LONG as i32);
                write.l(*v);
            }
            ObjectValue::Float(v) => {
                write.b(object_type::FLOAT as i32);
                write.f(*v);
            }
            ObjectValue::Double(v) => {
                write.b(object_type::DOUBLE as i32);
                write.d(*v);
            }
            ObjectValue::Str(v) => {
                write.b(object_type::STRING as i32);
                Self::write_string(write, Some(v));
            }
            ObjectValue::Content { kind, id } => {
                write.b(object_type::CONTENT as i32);
                write.b(kind.ordinal() as i32);
                write.s(*id as i32);
            }
            ObjectValue::Bool(v) => {
                write.b(object_type::BOOLEAN as i32);
                write.bool(*v);
            }
            ObjectValue::Bytes(v) => {
                if v.len() > MAX_BYTE_ARRAY_SIZE {
                    panic!("Array size too large: {}", v.len());
                }
                write.b(object_type::BYTE_ARRAY as i32);
                write.i(v.len() as i32);
                write.bytes_slice(v);
            }
            ObjectValue::Ints(v) => {
                if v.len() > MAX_ARRAY_SIZE {
                    panic!("Array size too large: {}", v.len());
                }
                write.b(object_type::INT_ARRAY as i32);
                Self::write_ints(write, v);
            }
            ObjectValue::Bools(v) => {
                if v.len() > MAX_ARRAY_SIZE {
                    panic!("Array size too large: {}", v.len());
                }
                write.b(object_type::BOOLEAN_ARRAY as i32);
                write.i(v.len() as i32);
                for b in v {
                    write.bool(*b);
                }
            }
            ObjectValue::Vec2(v) => {
                write.b(object_type::VEC2 as i32);
                write.f(v.x);
                write.f(v.y);
            }
            ObjectValue::Vec2s(v) => {
                if v.len() > MAX_ARRAY_SIZE {
                    panic!("Array size too large: {}", v.len());
                }
                write.b(object_type::VEC2_ARRAY as i32);
                write.s(v.len() as i32);
                for vec in v {
                    write.f(vec.x);
                    write.f(vec.y);
                }
            }
            ObjectValue::Point2(v) => {
                write.b(object_type::POINT2 as i32);
                write.s(v.x);
                write.s(v.y);
            }
            ObjectValue::Point2s(v) => {
                if v.len() > MAX_ARRAY_SIZE {
                    panic!("Array size too large: {}", v.len());
                }
                write.b(object_type::POINT2_ARRAY as i32);
                write.s(v.len() as i32);
                for point in v {
                    write.s(point.x);
                    write.s(point.y);
                }
            }
            ObjectValue::Team(id) => {
                write.b(object_type::TEAM as i32);
                write.b(*id);
            }
            ObjectValue::Unit(id) => {
                write.b(object_type::UNIT as i32);
                write.i(*id);
            }
            ObjectValue::Objects(v) => {
                if v.len() > MAX_ARRAY_SIZE {
                    panic!("Array size too large: {}", v.len());
                }
                write.b(object_type::OBJECT_ARRAY as i32);
                write.i(v.len() as i32);
                for item in v {
                    Self::write_object(write, item);
                }
            }
        }
    }

    /// Reads an object written by [`TypeIO::write_object`].
    ///
    /// `content` resolves `(type, id)` pairs; `None` turns content into
    /// [`ObjectValue::Null`]. Nested arrays are rejected unless
    /// `allow_arrays` is true, like upstream.
    pub fn read_object(
        read: &mut Reads<'_>,
        content: Option<&ContentLoader>,
        safe: bool,
        allow_arrays: bool,
    ) -> ObjectValue {
        let kind = read.ub() as u8;
        Self::read_object_typed(read, content, safe, allow_arrays, kind)
    }

    /// [`TypeIO::read_object`] with an already-read type tag.
    pub fn read_object_typed(
        read: &mut Reads<'_>,
        content: Option<&ContentLoader>,
        safe: bool,
        allow_arrays: bool,
        kind: u8,
    ) -> ObjectValue {
        // Build plans use a much lower limit (Java `safe ? maxArraySize : 200`).
        let max_array_size = if safe { MAX_ARRAY_SIZE } else { 200 };

        match kind {
            object_type::NULL => ObjectValue::Null,
            object_type::INTEGER => ObjectValue::Int(read.i()),
            object_type::LONG => ObjectValue::Long(read.l()),
            object_type::FLOAT => ObjectValue::Float(read.f()),
            object_type::DOUBLE => ObjectValue::Double(read.d()),
            object_type::STRING => {
                if read.bool() {
                    ObjectValue::Str(read.str_limited(if safe { 1200 } else { 0 }))
                } else {
                    ObjectValue::Null
                }
            }
            object_type::CONTENT => {
                let ord = read.b() as u8;
                let id = read.s();
                let kind = ContentType::ALL.get(ord as usize).copied();
                match (kind, content) {
                    (Some(kind), Some(loader)) => {
                        if loader.get_by_id(kind, id).is_some() {
                            ObjectValue::Content { kind, id }
                        } else {
                            ObjectValue::Null
                        }
                    }
                    (Some(kind), None) => ObjectValue::Content { kind, id },
                    _ => ObjectValue::Null,
                }
            }
            object_type::BOOLEAN => ObjectValue::Bool(read.bool()),
            object_type::BYTE_ARRAY => {
                if !allow_arrays {
                    panic!("Nested arrays are not allowed");
                }
                let len = read.i();
                if len < 0 || len as usize > MAX_BYTE_ARRAY_SIZE {
                    panic!("Invalid array size: {}", len);
                }
                ObjectValue::Bytes(read.bytes(len as usize))
            }
            object_type::BOOLEAN_ARRAY => {
                if !allow_arrays {
                    panic!("Nested arrays are not allowed");
                }
                let len = read.i();
                if len < 0 || len as usize > max_array_size {
                    panic!("Invalid array size: {}", len);
                }
                let mut out = Vec::with_capacity(len as usize);
                for _ in 0..len {
                    out.push(read.bool());
                }
                ObjectValue::Bools(out)
            }
            object_type::INT_ARRAY => {
                if !allow_arrays {
                    panic!("Nested arrays are not allowed");
                }
                ObjectValue::Ints(Self::read_ints(read))
            }
            object_type::VEC2 => ObjectValue::Vec2(Vec2::new(read.f(), read.f())),
            object_type::VEC2_ARRAY => {
                if !allow_arrays {
                    panic!("Nested arrays are not allowed");
                }
                let len = read.s() as i32;
                if len < 0 || len as usize > max_array_size {
                    panic!("Invalid array size: {}", len);
                }
                let mut out = Vec::with_capacity(len as usize);
                for _ in 0..len {
                    out.push(Vec2::new(read.f(), read.f()));
                }
                ObjectValue::Vec2s(out)
            }
            object_type::POINT2 => {
                ObjectValue::Point2(Point2::new(read.s() as i32, read.s() as i32))
            }
            object_type::POINT2_ARRAY => {
                if !allow_arrays {
                    panic!("Nested arrays are not allowed");
                }
                let len = read.s();
                if len < 0 || len as usize > max_array_size {
                    panic!("Invalid array size: {}", len);
                }
                let mut out = Vec::with_capacity(len as usize);
                for _ in 0..len {
                    out.push(Point2::new(read.s() as i32, read.s() as i32));
                }
                ObjectValue::Point2s(out)
            }
            object_type::TEAM => ObjectValue::Team(read.ub()),
            object_type::UNIT => ObjectValue::Unit(read.i()),
            object_type::OBJECT_ARRAY => {
                if !allow_arrays {
                    panic!("Nested arrays are not allowed");
                }
                let len = read.i();
                if len < 0 || len as usize > max_array_size {
                    panic!("Invalid array size: {}", len);
                }
                let mut out = Vec::with_capacity(len as usize);
                for _ in 0..len {
                    out.push(Self::read_object(read, content, safe, false));
                }
                ObjectValue::Objects(out)
            }
            // Removed/unsupported in this port: written as null by design.
            object_type::LEGACY => {
                read.b();
                ObjectValue::Null
            }
            _ => panic!("Unknown object type: {}", kind),
        }
    }

    /// `writeString(Writes, String)`: presence byte, then the string.
    pub fn write_string(write: &mut Writes, string: Option<&str>) {
        match string {
            Some(v) => {
                write.b(1);
                write.str(v);
            }
            None => write.b(0),
        }
    }

    /// `readString(Reads)`.
    pub fn read_string(read: &mut Reads<'_>) -> Option<String> {
        if read.bool() {
            Some(read.str())
        } else {
            None
        }
    }

    /// `writeBytes(Writes, byte[])`: short length, then bytes.
    pub fn write_bytes(write: &mut Writes, bytes: &[u8]) {
        write.s(bytes.len() as i32);
        write.bytes_slice(bytes);
    }

    /// `readBytes(Reads)`.
    pub fn read_bytes(read: &mut Reads<'_>) -> Vec<u8> {
        let length = read.s();
        read.bytes(length.max(0) as usize)
    }

    /// `writeInts(Writes, int[])`: short length, then ints.
    pub fn write_ints(write: &mut Writes, ints: &[i32]) {
        write.s(ints.len() as i32);
        for i in ints {
            write.i(*i);
        }
    }

    /// `readInts(Reads)`.
    pub fn read_ints(read: &mut Reads<'_>) -> Vec<i32> {
        let length = read.s();
        let mut out = Vec::with_capacity(length.max(0) as usize);
        for _ in 0..length.max(0) {
            out.push(read.i());
        }
        out
    }

    pub fn write_point2(write: &mut Writes, point: &Point2) {
        write.s(point.x);
        write.s(point.y);
    }

    pub fn read_point2(read: &mut Reads<'_>) -> Point2 {
        Point2::new(read.s() as i32, read.s() as i32)
    }

    /// `writeEntity(Writes, Entityc)`: unit id.
    pub fn write_entity(write: &mut Writes, unit: Option<&Unit>) {
        match unit {
            Some(u) => {
                write.i(crate::entities::Entityc::id(u));
            }
            None => write.i(-1),
        }
    }

    /// `readEntity(Reads)`: entity id (`None` when negative — the entity group
    /// lookup belongs to the caller until `Groups` supports ids).
    pub fn read_entity(read: &mut Reads<'_>) -> Option<i32> {
        let id = read.i();
        if id < 0 {
            None
        } else {
            Some(id)
        }
    }

    /// `writeTeam(Writes, Team)`: a byte id, `-1` for null.
    pub fn write_team(write: &mut Writes, team: Option<&Team>) {
        write.b(team.map(|t| t.id as i32).unwrap_or(-1));
    }

    /// `readTeam(Reads)`.
    pub fn read_team(read: &mut Reads<'_>) -> Option<Arc<Team>> {
        let id = read.b();
        if id < 0 {
            None
        } else {
            Some(crate::game::team(id as i32).clone())
        }
    }

    /// Convenience: content value for a piece of content.
    pub fn content_value(content: &dyn Content) -> ObjectValue {
        ObjectValue::Content {
            kind: content.content_type(),
            id: content.id(),
        }
    }
}

use std::sync::Arc;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::items::Items;

    fn loader() -> (ContentLoader, Items) {
        let mut loader = ContentLoader::new();
        let items = Items::load(&mut loader);
        (loader, items)
    }

    fn roundtrip(value: ObjectValue) -> ObjectValue {
        let mut w = Writes::new();
        TypeIO::write_object(&mut w, &value);
        let bytes = w.into_bytes();
        let mut r = Reads::new(&bytes);
        let out = TypeIO::read_object(&mut r, None, false, true);
        assert!(r.is_empty(), "not all bytes consumed for {value:?}");
        out
    }

    #[test]
    fn scalars_roundtrip_with_type_tags() {
        assert_eq!(roundtrip(ObjectValue::Null), ObjectValue::Null);
        assert_eq!(roundtrip(ObjectValue::Int(-7)), ObjectValue::Int(-7));
        assert_eq!(
            roundtrip(ObjectValue::Long(i64::MIN)),
            ObjectValue::Long(i64::MIN)
        );
        assert_eq!(roundtrip(ObjectValue::Float(1.5)), ObjectValue::Float(1.5));
        assert_eq!(
            roundtrip(ObjectValue::Double(-2.5)),
            ObjectValue::Double(-2.5)
        );
        assert_eq!(roundtrip(ObjectValue::Bool(true)), ObjectValue::Bool(true));
        assert_eq!(
            roundtrip(ObjectValue::Str("hi".into())),
            ObjectValue::Str("hi".into())
        );

        // The first byte is always the type tag.
        let mut w = Writes::new();
        TypeIO::write_object(&mut w, &ObjectValue::Int(1));
        assert_eq!(w.bytes()[0], object_type::INTEGER);
    }

    #[test]
    fn arrays_and_vectors() {
        assert_eq!(
            roundtrip(ObjectValue::Ints(vec![1, -2, 3])),
            ObjectValue::Ints(vec![1, -2, 3])
        );
        assert_eq!(
            roundtrip(ObjectValue::Bools(vec![true, false, true])),
            ObjectValue::Bools(vec![true, false, true])
        );
        assert_eq!(
            roundtrip(ObjectValue::Bytes(vec![1, 2, 255])),
            ObjectValue::Bytes(vec![1, 2, 255])
        );
        assert_eq!(
            roundtrip(ObjectValue::Vec2(Vec2::new(1.0, -2.0))),
            ObjectValue::Vec2(Vec2::new(1.0, -2.0))
        );
        assert_eq!(
            roundtrip(ObjectValue::Vec2s(vec![Vec2::new(0.0, 1.0)])),
            ObjectValue::Vec2s(vec![Vec2::new(0.0, 1.0)])
        );
        assert_eq!(
            roundtrip(ObjectValue::Point2(Point2::new(-12, 34))),
            ObjectValue::Point2(Point2::new(-12, 34))
        );
        assert_eq!(
            roundtrip(ObjectValue::Point2s(vec![
                Point2::new(1, 2),
                Point2::new(-3, 4)
            ])),
            ObjectValue::Point2s(vec![Point2::new(1, 2), Point2::new(-3, 4)])
        );
        let nested = ObjectValue::Objects(vec![
            ObjectValue::Int(1),
            ObjectValue::Str("x".into()),
            ObjectValue::Null,
        ]);
        assert_eq!(roundtrip(nested.clone()), nested);
    }

    #[test]
    fn content_and_team_values() {
        let (loader, items) = loader();
        let value = TypeIO::content_value(items.copper.as_ref());
        assert_eq!(
            value,
            ObjectValue::Content {
                kind: ContentType::Item,
                id: 0
            }
        );

        let mut w = Writes::new();
        TypeIO::write_object(&mut w, &value);
        let bytes = w.into_bytes();
        let mut r = Reads::new(&bytes);
        assert_eq!(
            TypeIO::read_object(&mut r, Some(&loader), false, true),
            value
        );

        // Unknown ids read back as null.
        let mut w = Writes::new();
        TypeIO::write_object(
            &mut w,
            &ObjectValue::Content {
                kind: ContentType::Item,
                id: 9999,
            },
        );
        let bytes = w.into_bytes();
        let mut r = Reads::new(&bytes);
        assert_eq!(
            TypeIO::read_object(&mut r, Some(&loader), false, true),
            ObjectValue::Null
        );

        assert_eq!(roundtrip(ObjectValue::Team(2)), ObjectValue::Team(2));
        assert_eq!(roundtrip(ObjectValue::Unit(42)), ObjectValue::Unit(42));
    }

    #[test]
    fn strings_bytes_and_ints_helpers() {
        let mut w = Writes::new();
        TypeIO::write_string(&mut w, Some("abc"));
        TypeIO::write_string(&mut w, None);
        TypeIO::write_bytes(&mut w, &[9, 8]);
        TypeIO::write_ints(&mut w, &[4, 5, 6]);
        let bytes = w.into_bytes();

        let mut r = Reads::new(&bytes);
        assert_eq!(TypeIO::read_string(&mut r), Some("abc".to_string()));
        assert_eq!(TypeIO::read_string(&mut r), None);
        assert_eq!(TypeIO::read_bytes(&mut r), vec![9, 8]);
        assert_eq!(TypeIO::read_ints(&mut r), vec![4, 5, 6]);
        assert!(r.is_empty());
    }

    #[test]
    fn teams_resolve_through_registry() {
        let mut w = Writes::new();
        let team = crate::game::team(1).clone();
        TypeIO::write_team(&mut w, Some(&team));
        TypeIO::write_team(&mut w, None);
        let bytes = w.into_bytes();

        let mut r = Reads::new(&bytes);
        assert_eq!(TypeIO::read_team(&mut r).unwrap().id, 1);
        assert!(TypeIO::read_team(&mut r).is_none());
    }

    #[test]
    #[should_panic(expected = "Nested arrays are not allowed")]
    fn nested_arrays_are_rejected() {
        let mut w = Writes::new();
        TypeIO::write_object(
            &mut w,
            &ObjectValue::Objects(vec![ObjectValue::Ints(vec![1])]),
        );
        let bytes = w.into_bytes();
        let mut r = Reads::new(&bytes);
        TypeIO::read_object(&mut r, None, false, true);
    }
}
