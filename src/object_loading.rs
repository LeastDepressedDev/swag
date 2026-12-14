#![allow(dead_code)]

use std::fmt::Display;

pub struct ObjectLoadError {
    error: &'static str,
    additional: Option<String>
}

pub mod obj_loading_errors {
    use crate::object_loading::ObjectLoadError;

    pub fn err_essential_field(field: &str) -> ObjectLoadError {
        ObjectLoadError::make("Essential field is missing", Some(String::from(field)))
    }

    pub fn err_invalid_type(field: &str, typename: &'static str) -> ObjectLoadError {
        ObjectLoadError::make("Invalid field type", Some(format!("{} should be {}", field, typename)))
    }

    pub fn err_num_doesnt_fit(field: &str, actual: usize, expected: usize) -> ObjectLoadError {
        ObjectLoadError::make("Number couldn't fit", Some(format!("Field \"{field}\" limited to {expected} bytes num. Got {actual}.")))
    }
}

impl Display for ObjectLoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.additional {
            Some(adt) => f.write_str(&format!("{}: {}", self.error, adt)),
            None => f.write_str(&format!("{}", self.error))
        }
    }
}


impl ObjectLoadError {
    pub fn make(error: &'static str, additional: Option<String>) -> Self {
        Self { error: error, additional: additional }
    }
}
