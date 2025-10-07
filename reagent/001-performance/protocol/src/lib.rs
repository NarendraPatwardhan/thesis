pub mod de;
pub mod error;
pub mod ser;

pub use de::{from_bytes, BytesDeserializer};
pub use error::{Error, Result};
pub use ser::{to_bytes, BytesSerializer};

#[cfg(test)]
mod tests {
    use super::*;
    use serde::{Deserialize, Serialize};

    #[test]
    fn test_bool() {
        match to_bytes(&true) {
            Ok(val) => {
                assert_eq!(val, vec![1]);
                match from_bytes::<bool>(&val) {
                    Ok(val) => assert_eq!(val, true),
                    Err(_) => unreachable!(),
                }
            }
            Err(_) => unreachable!(),
        }
    }

    #[test]
    fn test_i8() {
        match to_bytes(&-1i8) {
            Ok(val) => {
                assert_eq!(val, vec![255]);
                match from_bytes::<i8>(&val) {
                    Ok(val) => assert_eq!(val, -1),
                    Err(_) => unreachable!(),
                }
            }
            Err(_) => unreachable!(),
        }
    }

    #[test]
    fn test_i16() {
        match to_bytes(&-1i16) {
            Ok(val) => {
                assert_eq!(val, vec![255, 255]);
                match from_bytes::<i16>(&val) {
                    Ok(val) => assert_eq!(val, -1),
                    Err(_) => unreachable!(),
                }
            }
            Err(_) => unreachable!(),
        }
    }

    #[test]
    fn test_i32() {
        match to_bytes(&-1i32) {
            Ok(val) => {
                assert_eq!(val, vec![255, 255, 255, 255]);
                match from_bytes::<i32>(&val) {
                    Ok(val) => assert_eq!(val, -1),
                    Err(_) => unreachable!(),
                }
            }
            Err(_) => unreachable!(),
        }
    }

    #[test]
    fn test_i64() {
        match to_bytes(&-1i64) {
            Ok(val) => {
                assert_eq!(val, vec![255, 255, 255, 255, 255, 255, 255, 255]);
                match from_bytes::<i64>(&val) {
                    Ok(val) => assert_eq!(val, -1),
                    Err(_) => unreachable!(),
                }
            }
            Err(_) => unreachable!(),
        }
    }

    #[test]
    fn test_u8() {
        match to_bytes(&1u8) {
            Ok(val) => {
                assert_eq!(val, vec![1]);
                match from_bytes::<u8>(&val) {
                    Ok(val) => assert_eq!(val, 1),
                    Err(_) => unreachable!(),
                }
            }
            Err(_) => unreachable!(),
        }
    }

    #[test]
    fn test_u16() {
        match to_bytes(&1u16) {
            Ok(val) => {
                assert_eq!(val, vec![1, 0]);
                match from_bytes::<u16>(&val) {
                    Ok(val) => assert_eq!(val, 1),
                    Err(_) => unreachable!(),
                }
            }
            Err(_) => unreachable!(),
        }
    }

    #[test]
    fn test_u32() {
        match to_bytes(&1u32) {
            Ok(val) => {
                assert_eq!(val, vec![1, 0, 0, 0]);
                match from_bytes::<u32>(&val) {
                    Ok(val) => assert_eq!(val, 1),
                    Err(_) => unreachable!(),
                }
            }
            Err(_) => unreachable!(),
        }
    }

    #[test]
    fn test_u64() {
        match to_bytes(&1u64) {
            Ok(val) => {
                assert_eq!(val, vec![1, 0, 0, 0, 0, 0, 0, 0]);
                match from_bytes::<u64>(&val) {
                    Ok(val) => assert_eq!(val, 1),
                    Err(_) => unreachable!(),
                }
            }
            Err(_) => unreachable!(),
        }
    }

    #[test]
    fn test_f32() {
        match to_bytes(&1.0f32) {
            Ok(val) => {
                assert_eq!(val, vec![0, 0, 128, 63]);
                match from_bytes::<f32>(&val) {
                    Ok(val) => assert_eq!(val, 1.0),
                    Err(_) => unreachable!(),
                }
            }
            Err(_) => unreachable!(),
        }
    }

    #[test]
    fn test_f64() {
        match to_bytes(&1.0f64) {
            Ok(val) => {
                assert_eq!(val, vec![0, 0, 0, 0, 0, 0, 240, 63]);
                match from_bytes::<f64>(&val) {
                    Ok(val) => assert_eq!(val, 1.0),
                    Err(_) => unreachable!(),
                }
            }
            Err(_) => unreachable!(),
        }
    }

    #[test]
    fn test_char() {
        match to_bytes(&'a') {
            Ok(val) => {
                assert_eq!(val, vec![97, 0, 0, 0]);
                match from_bytes::<char>(&val) {
                    Ok(val) => assert_eq!(val, 'a'),
                    Err(_) => unreachable!(),
                }
            }
            Err(_) => unreachable!(),
        }
    }

    #[test]
    fn test_str() {
        let obj = "hello";
        match to_bytes(&obj) {
            Ok(val) => {
                assert_eq!(val, vec![5, 0, 0, 0, 104, 101, 108, 108, 111]);
                match from_bytes::<&str>(&val) {
                    Ok(val) => assert_eq!(val, obj),
                    Err(e) => panic!("{}", e),
                }
            }
            Err(_) => unreachable!(),
        }
    }

    #[test]
    fn test_bytes() {
        let obj = b"hello";
        match to_bytes(&obj) {
            Ok(val) => {
                assert_eq!(val, vec![5, 0, 0, 0, 104, 101, 108, 108, 111]);
                match from_bytes::<&[u8]>(&val) {
                    Ok(val) => assert_eq!(val, obj),
                    Err(_) => unreachable!(),
                }
            }
            Err(_) => unreachable!(),
        }
    }

    #[test]
    fn test_none() {
        let obj: Option<i32> = None;
        match to_bytes(&obj) {
            Ok(val) => {
                assert_eq!(val, vec![1, 0, 0, 0, 0]);
                match from_bytes::<Option<i32>>(&val) {
                    Ok(val) => assert_eq!(val, obj),
                    Err(_) => unreachable!(),
                }
            }
            Err(_) => unreachable!(),
        }
    }

    #[test]
    fn test_some() {
        let obj: Option<u8> = Some(1);
        match to_bytes(&obj) {
            Ok(val) => {
                assert_eq!(val, vec![2, 0, 0, 0, 1, 1]);
                match from_bytes::<Option<u8>>(&val) {
                    Ok(val) => assert_eq!(val, obj),
                    Err(_) => unreachable!(),
                }
            }
            Err(_) => unreachable!(),
        }
    }

    #[test]
    fn test_unit() {
        match to_bytes(&()) {
            Ok(val) => {
                assert_eq!(val, vec![0]);
                match from_bytes::<()>(&val) {
                    Ok(val) => assert_eq!(val, ()),
                    Err(_) => unreachable!(),
                }
            }
            Err(_) => unreachable!(),
        }
    }

    #[test]
    fn test_unit_struct() {
        #[derive(Serialize, Deserialize, Debug, PartialEq)]
        struct Unit;

        let obj = Unit;
        match to_bytes(&obj) {
            Ok(val) => {
                assert_eq!(val, vec![0]);
                match from_bytes::<Unit>(&val) {
                    Ok(val) => assert_eq!(val, obj),
                    Err(_) => unreachable!(),
                }
            }
            Err(_) => unreachable!(),
        }
    }

    #[test]
    fn test_unit_variant() {
        #[derive(Serialize, Deserialize, Debug, PartialEq)]
        enum Enum {
            Unit,
        }

        let obj = Enum::Unit;
        match to_bytes(&obj) {
            Ok(val) => {
                assert_eq!(val, vec![1, 0, 0, 0, 0]);
                match from_bytes::<Enum>(&val) {
                    Ok(val) => assert_eq!(val, obj),
                    Err(_) => unreachable!(),
                }
            }
            Err(_) => unreachable!(),
        }
    }

    #[test]
    fn test_newtype_struct() {
        #[derive(Serialize, Deserialize, Debug, PartialEq)]
        struct Newtype(i32);

        let obj = Newtype(1);
        match to_bytes(&obj) {
            Ok(val) => {
                assert_eq!(val, vec![4, 0, 0, 0, 1, 0, 0, 0]);
                match from_bytes::<Newtype>(&val) {
                    Ok(val) => assert_eq!(val, obj),
                    Err(_) => unreachable!(),
                }
            }
            Err(_) => unreachable!(),
        }
    }

    #[test]
    fn test_newtype_variant() {
        #[derive(Serialize, Deserialize, Debug, PartialEq)]
        enum Enum {
            Newtype(i32),
        }

        let obj = Enum::Newtype(1);
        match to_bytes(&obj) {
            Ok(val) => {
                assert_eq!(val, vec![5, 0, 0, 0, 0, 1, 0, 0, 0]);
                match from_bytes::<Enum>(&val) {
                    Ok(val) => assert_eq!(val, obj),
                    Err(_) => unreachable!(),
                }
            }
            Err(_) => unreachable!(),
        }
    }

    #[test]
    fn test_seq() {
        let obj = vec![1, 2, 3];
        match to_bytes(&obj) {
            Ok(val) => {
                assert_eq!(val, vec![12, 0, 0, 0, 1, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0]);
                match from_bytes::<Vec<i32>>(&val) {
                    Ok(val) => assert_eq!(val, obj),
                    Err(_) => unreachable!(),
                }
            }
            Err(_) => unreachable!(),
        }
    }

    #[test]
    fn test_tuple() {
        let obj = (1, 2, 3);
        match to_bytes(&obj) {
            Ok(val) => {
                assert_eq!(val, vec![12, 0, 0, 0, 1, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0]);
                match from_bytes::<(i32, i32, i32)>(&val) {
                    Ok(val) => assert_eq!(val, obj),
                    Err(_) => unreachable!(),
                }
            }
            Err(_) => unreachable!(),
        }
    }

    #[test]
    fn test_tuple_struct() {
        #[derive(Serialize, Deserialize, Debug, PartialEq)]
        struct Tuple(i32, i32, i32);

        let obj = Tuple(1, 2, 3);
        match to_bytes(&obj) {
            Ok(val) => {
                assert_eq!(val, vec![12, 0, 0, 0, 1, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0]);
                match from_bytes::<Tuple>(&val) {
                    Ok(val) => assert_eq!(val, obj),
                    Err(_) => unreachable!(),
                }
            }
            Err(_) => unreachable!(),
        }
    }

    #[test]
    fn test_tuple_variant() {
        #[derive(Serialize, Deserialize, Debug, PartialEq)]
        enum Enum {
            Tuple(i32, i32, i32),
        }

        let obj = Enum::Tuple(1, 2, 3);
        match to_bytes(&obj) {
            Ok(val) => {
                assert_eq!(
                    val,
                    vec![13, 0, 0, 0, 0, 1, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0]
                );
                match from_bytes::<Enum>(&val) {
                    Ok(val) => assert_eq!(val, obj),
                    Err(_) => unreachable!(),
                }
            }
            Err(_) => unreachable!(),
        }
    }

    #[test]
    fn test_map() {
        use std::collections::HashMap;

        let mut map: HashMap<&str, i8> = HashMap::new();
        map.insert("a", 1);
        map.insert("b", 2);
        map.insert("c", 3);

        match to_bytes(&map) {
            Ok(val) => {
                assert_eq!(val[..4], vec![18, 0, 0, 0]);
                match from_bytes::<HashMap<&str, i8>>(&val) {
                    Ok(val) => {
                        assert_eq!(val, map);
                    }
                    Err(_) => unreachable!(),
                }
            }
            Err(_) => unreachable!(),
        }
    }

    #[test]
    fn test_struct() {
        #[derive(Serialize, Deserialize, Debug, PartialEq)]
        struct Struct {
            a: i32,
            b: i32,
            c: i32,
        }

        let obj = Struct { a: 1, b: 2, c: 3 };
        match to_bytes(&obj) {
            Ok(val) => {
                assert_eq!(val, vec![12, 0, 0, 0, 1, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0]);
                match from_bytes::<Struct>(&val) {
                    Ok(val) => assert_eq!(val, obj),
                    Err(_) => unreachable!(),
                }
            }
            Err(_) => unreachable!(),
        }
    }

    #[test]
    fn test_struct_variant() {
        #[derive(Serialize, Deserialize, Debug, PartialEq)]
        enum Enum {
            Struct { a: i32, b: i32, c: i32 },
        }

        let obj = Enum::Struct { a: 1, b: 2, c: 3 };
        match to_bytes(&obj) {
            Ok(val) => {
                assert_eq!(
                    val,
                    vec![13, 0, 0, 0, 0, 1, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0]
                );
                match from_bytes::<Enum>(&val) {
                    Ok(val) => assert_eq!(val, obj),
                    Err(_) => unreachable!(),
                }
            }
            Err(_) => unreachable!(),
        }
    }
}
