use shared_yaml::Value;
use std::collections::HashMap;

pub(super) type Catalog = HashMap<String, String>;

pub(super) fn parse(value: Value) -> Result<Catalog, String> {
    let mut strings = Catalog::new();
    visit(value, "", &mut strings)?;
    Ok(strings)
}

fn visit(value: Value, prefix: &str, strings: &mut Catalog) -> Result<(), String> {
    let Value::Mapping(map) = value else {
        return Err(format!("Expected a mapping at {prefix}"));
    };
    for (k, v) in map {
        let Some(name) = k.as_str().filter(|s| !s.trim().is_empty()) else {
            return Err(format!("Expected a text key in {prefix}"));
        };
        let path = if prefix.is_empty() {
            name.to_owned()
        } else {
            format!("{prefix}.{name}")
        };
        match v {
            Value::String(text) => {
                if strings.insert(path.clone(), text).is_some() {
                    return Err(format!("Duplicate key: {path}"));
                }
            }
            Value::Mapping(_) => visit(v, &path, strings)?,
            _ => return Err(format!("Expected text or a section at {path}")),
        }
    }
    Ok(())
}
