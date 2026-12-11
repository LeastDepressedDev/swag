#![allow(unused)]

use std::{fs, path};

use serde_json::{Value::{self}, json};

pub struct LinkedObject {
    name: String,
    zip: String,
    descr: String,
    rating: usize
}

pub struct Volume {
    objects: Vec<LinkedObject>
}

type VolumeWriteResult = Result<(), std::io::Error>;
impl Volume {

    pub fn new() -> Volume {
        Volume {
            objects: Vec::new()
        }
    }

    pub fn write(&self, pth: &path::PathBuf) -> VolumeWriteResult {fs::write(pth, &self.to_string())}

    pub fn new_write(pth: &path::PathBuf) -> VolumeWriteResult {Volume::new().write(pth)}
}

impl ToString for Volume {
    fn to_string(&self) -> String {
        let mut obj = json!({});

        obj["objects"] = Value::Array(self.objects.iter().map(|x| json!({
            "name": &x.name,
            "zip": &x.zip,
            "descr": &x.descr,
            "rating": &x.rating
        })).collect());

        obj.to_string()
    }
}

impl From<serde_json::Value> for Volume {
    fn from(value: serde_json::Value) -> Self {
        Volume { objects: value["objects"].as_array().expect("Expected existing key")
            .iter().map(|x| LinkedObject { 
                name: x["name"].as_str().expect("Expected str").to_string(), 
                zip: x["zip"].as_str().expect("Expected str").to_string(), 
                descr: x["descr"].as_str().expect("Expected str").to_string(), 
                rating: x["rating"].as_u64().expect("msg") as usize
            }).collect()
        }
    }
}

#[cfg(test)]
mod volume_export_tests {
    use std::{fs, path};

    use crate::volume::Volume;


    #[test]
    fn export_volume_test() {
        let mut vol = Volume::new();
        vol.objects.push(super::LinkedObject { 
            name: String::new(), 
            zip: String::new(), 
            descr: String::new(), 
            rating: 0 });
        assert_eq!(vol.objects.len(), 1);
        let test_dir = std::env::temp_dir().join("swag_test_tmp"); fs::create_dir(&test_dir);
        println!("{}", test_dir.clone().into_string().unwrap());
        assert!(vol.write(&test_dir.clone().join("test_volume")).is_ok());
    }
}