//! `f_ield<` (XN11): a field of an object imported with `d_ata<`, by
//! its key, as the export it is bound to.

use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use crate::Field;

/// The fields of each object of one data file, by the object's export.
pub type Objects = BTreeMap<String, Vec<Field>>;

/// The export `"key" f_ield< "d:object"` stands for (`d:objectKey`), the
/// object one that the data file imported as `d` holds; `data` holds a
/// file's objects per alias. An error names what is wrong and, for an
/// unknown key, lists the object's keys.
pub fn field(
    data: &HashMap<String, Rc<Objects>>,
    key: &str,
    object: &str,
) -> Result<String, String> {
    let (key, object) = (key.trim(), object.trim());
    let Some((alias, name)) = object.split_once(':') else {
        return Err(format!(
            "f_ield< takes an object imported with d_ata< on its right, as alias:name (\"d:db\"), not {object:?}"
        ));
    };
    let Some(objects) = data.get(alias) else {
        return Err(format!(
            "no data file is imported as {alias}:; f_ield< finds fields of what d_ata< imports (\"{alias}:\" d_ata< \"file.xtln\")"
        ));
    };
    let Some(fields) = objects.get(name) else {
        return Err(format!(
            "{object} is not an object of the data file imported as {alias}:"
        ));
    };
    match fields.iter().find(|f| f.key == key) {
        Some(f) => Ok(format!("{alias}:{}", f.name)),
        None => {
            let keys: Vec<String> = fields.iter().map(|f| format!("{:?}", f.key)).collect();
            Err(format!(
                "{object} has no field {key:?}; its fields are {}",
                keys.join(", ")
            ))
        }
    }
}
