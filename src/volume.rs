#![allow(dead_code)]

use std::{fs, path::{self, PathBuf}};

use serde_json::{Number, Value::{self}, json};

use crate::object_loading::{ObjectLoadError, obj_loading_errors};

pub struct LinkedObject {
    name: String,
    zip: PathBuf,
    descr: String,
    rating: f32 // Limited by 10
}

impl LinkedObject {
    const NAME_FIELD: &'static str = "name";
    const ZIP_PATH_FIELD: &'static str = "name";
    const DESCRIPTION_FIELD: &'static str = "name";
    const RATING_FIELD: &'static str = "name";


    pub fn to_json(&self) -> Value {
        json!({
            LinkedObject::NAME_FIELD: &self.name,
            LinkedObject::ZIP_PATH_FIELD: &self.zip.to_str().expect("Non utf-8. Expected by the conditions."),
            LinkedObject::DESCRIPTION_FIELD: &self.descr,
            LinkedObject::RATING_FIELD: &self.rating
        })
    }

    pub fn from_json(obj: &Value, source_path: &PathBuf) -> Result<Self, ObjectLoadError> {
        let name = String::from(obj.get(LinkedObject::NAME_FIELD)
            .ok_or(obj_loading_errors::err_essential_field(
                LinkedObject::NAME_FIELD
            ))?
                .as_str()
            .ok_or(obj_loading_errors::err_invalid_type(
                LinkedObject::NAME_FIELD, 
                "utf8_string"
            ))?
        );



        let path = PathBuf::from(
            obj.get(LinkedObject::ZIP_PATH_FIELD)
            .ok_or(obj_loading_errors::err_essential_field(
                LinkedObject::ZIP_PATH_FIELD
            ))?
                .as_str()
            .ok_or(obj_loading_errors::err_invalid_type(
                LinkedObject::ZIP_PATH_FIELD, 
                "utf8_string"
            ))?
        );

        if path.is_absolute() {
            return Err(ObjectLoadError::make("Absolute path in linked object", 
                Some(name)));
        }

        let path = source_path.join(path);

        if !path.exists() {
            return Err(ObjectLoadError::make("Object's zip does not exists", 
                Some(name)));
        }



        let descr = obj.get(LinkedObject::DESCRIPTION_FIELD)
            .ok_or(obj_loading_errors::err_essential_field(
                LinkedObject::DESCRIPTION_FIELD
            ))?
                .as_str()
            .ok_or(obj_loading_errors::err_invalid_type(
                LinkedObject::DESCRIPTION_FIELD, 
                "utf8_string"
            ))?
        ;
        


        let rating = obj.get(LinkedObject::RATING_FIELD)
            .ok_or(obj_loading_errors::err_essential_field(
                LinkedObject::RATING_FIELD
            ))?
                .as_f64()
            .ok_or(obj_loading_errors::err_invalid_type(
                LinkedObject::RATING_FIELD, 
                "float"
            ))?
        ;
            
        if (rating as f32).is_nan() {
            return Err(
                obj_loading_errors::err_invalid_type(
                    LinkedObject::RATING_FIELD,
                    "f32"
                ));
        }



        Ok(Self {
            name: name,
            zip: path,
            descr: String::from(descr),
            rating: rating as f32
        })
    }
}

pub struct Volume {
    objects: Vec<LinkedObject>,
    name: String,
    version: u32
}

type VolumeWriteResult = Result<(), std::io::Error>;

// Active methods
impl Volume {
    const DEFAULT_VOLUME_NAME: &'static str = "Unnamed storage volume";

    pub fn new() -> Volume {
        Self::tagged(None, None)
    }

    // TODO: Implement in new command
    pub fn tagged(name: Option<String>, ver: Option<u32>) -> Volume {
        Self { objects: Vec::new(), 
            name: name.unwrap_or(String::from(Volume::DEFAULT_VOLUME_NAME)),
            version: ver.unwrap_or(0)
        }
    }

    pub fn write(&self, pth: &path::PathBuf) -> VolumeWriteResult {fs::write(pth, &self.to_string())}

    pub fn new_write(pth: &path::PathBuf) -> VolumeWriteResult {Volume::new().write(pth)}
}

impl ToString for Volume {
    fn to_string(&self) -> String {
        let mut obj = json!({});

        obj["objects"] = Value::Array(self.objects.iter().map(|x| x.to_json()).collect());

        obj[Volume::NAME_FIELD] = Value::String(self.name.clone());
        obj[Volume::VERSION_FIELD] = Value::Number(Number::from(self.version));

        // TODO: Implement auto non utf-8 utf8_string correction, for now it will panic
        serde_json::to_string_pretty(&obj).expect("Valid utf8_string construction")
    }
}


/// Parsing
impl Volume {
    const OBJECTS_FIELD: &'static str = "objects";
    const NAME_FIELD: &'static str = "name";
    const VERSION_FIELD: &'static str = "version";

    fn from(path: &PathBuf) -> Result<Self, ObjectLoadError> {
        if !path.exists() {return Err(ObjectLoadError::make("Input file does not exists", None));}
        let value: Value = serde_json::from_reader(
            fs::File::open(path)
            .map_err(|_| ObjectLoadError::make("Failed to open input file", None))?
            )
            .map_err(|_| ObjectLoadError::make("Failed to read input file", None))?
        ;

        let objects = value.get(Volume::OBJECTS_FIELD)
            .ok_or(obj_loading_errors::err_essential_field(
                Volume::OBJECTS_FIELD
            ))?
                .as_array()
            .ok_or(obj_loading_errors::err_invalid_type(
                Volume::OBJECTS_FIELD, 
                "array/list"
            ))?
            .iter().map(|x| LinkedObject { 
                name: x["name"].as_str().expect("Expected str").to_string(), 
                zip: PathBuf::from(x["zip"].as_str().expect("Expected str").to_string()), 
                descr: x["descr"].as_str().expect("Expected str").to_string(), 
                rating: x["rating"].as_f64().expect("msg") as f32
            })
            .collect()
        ;

        let name_ref = value.get(Volume::NAME_FIELD)
            .ok_or(obj_loading_errors::err_essential_field(
                Volume::NAME_FIELD
            ))?
                .as_str()
            .ok_or(obj_loading_errors::err_invalid_type(
                Volume::NAME_FIELD, 
                "utf8_string"
            ))?
        ;

        let ver = value.get(Volume::VERSION_FIELD)
            .ok_or(obj_loading_errors::err_essential_field(
                Volume::VERSION_FIELD
            ))?
                .as_u64()
            .ok_or(obj_loading_errors::err_invalid_type(
                Volume::VERSION_FIELD, 
                "integer"
            ))?;

        if ver > u32::MAX as u64 {
            return Err(
                obj_loading_errors::err_num_doesnt_fit(
                Volume::VERSION_FIELD, 
                8, 4)
            );
        }

        Ok(Volume {
            objects: objects,
            name: String::from(name_ref),
            version: ver as u32
        })
    }
}

#[cfg(test)]
mod volume_export_tests {
    use std::{fs, path::PathBuf};

    use crate::volume::Volume;


    #[test]
    fn export_volume_test() {
        let mut vol = Volume::new();
        vol.objects.push(super::LinkedObject { 
            name: String::new(), 
            zip: PathBuf::from(String::new()), 
            descr: String::new(), 
            rating: 0f32 });
        assert_eq!(vol.objects.len(), 1);
        let test_dir = std::env::temp_dir().join("swag_test_tmp"); let _ = fs::create_dir(&test_dir);
        println!("{}", test_dir.clone().into_string().unwrap());
        assert!(vol.write(&test_dir.clone().join("test_volume")).is_ok());
    }
}