use crate::value::{MapData, Value};

const MAX_DEPTH: i32 = 64;

pub fn parse(src: &str) -> Result<Value, String> {
    let table: toml::Table = src.parse().map_err(|_| "invalid TOML".to_string())?;
    table_to_value(&table, 0)
}

pub fn stringify(v: &Value) -> Result<String, String> {
    let table = value_to_table(v, 0)?;
    toml::to_string(&table).map_err(|_| "cannot stringify TOML".to_string())
}

fn table_to_value(table: &toml::Table, depth: i32) -> Result<Value, String> {
    if depth > MAX_DEPTH {
        return Err("TOML nesting too deep".to_string());
    }
    let mut data = MapData {
        order: Vec::new(),
        fields: std::collections::HashMap::new(),
    };
    for (key, val) in table {
        data.order.push(key.clone());
        data.fields
            .insert(key.clone(), toml_to_value(val, depth + 1)?);
    }
    Ok(Value::map(data))
}

fn toml_to_value(v: &toml::Value, depth: i32) -> Result<Value, String> {
    if depth > MAX_DEPTH {
        return Err("TOML nesting too deep".to_string());
    }
    match v {
        toml::Value::String(s) => Ok(Value::String(s.clone())),
        toml::Value::Integer(n) => Ok(Value::Int(*n)),
        toml::Value::Float(n) => Ok(Value::Float(*n)),
        toml::Value::Boolean(b) => Ok(Value::Bool(*b)),
        toml::Value::Datetime(d) => Ok(Value::String(d.to_string())),
        toml::Value::Array(items) => {
            let mut out = Vec::new();
            for item in items {
                out.push(toml_to_value(item, depth + 1)?);
            }
            Ok(Value::array(out))
        }
        toml::Value::Table(table) => table_to_value(table, depth),
    }
}

fn value_to_table(v: &Value, depth: i32) -> Result<toml::Table, String> {
    match v {
        Value::Map(dict) => {
            let dict = dict.borrow();
            let mut table = toml::Table::new();
            for key in &dict.order {
                let Some(val) = dict.fields.get(key) else {
                    continue;
                };
                table.insert(key.clone(), value_to_toml(val, depth + 1)?);
            }
            Ok(table)
        }
        Value::Struct(rec) => {
            let rec = rec.borrow();
            let mut table = toml::Table::new();
            for key in &rec.order {
                let Some(val) = rec.fields.get(key) else {
                    continue;
                };
                table.insert(key.clone(), value_to_toml(val, depth + 1)?);
            }
            Ok(table)
        }
        _ => Err("toml.stringify expects a Map".to_string()),
    }
}

fn value_to_toml(v: &Value, depth: i32) -> Result<toml::Value, String> {
    if depth > MAX_DEPTH {
        return Err("TOML nesting too deep".to_string());
    }
    match v {
        Value::Bool(b) => Ok(toml::Value::Boolean(*b)),
        Value::Int(n) => Ok(toml::Value::Integer(*n)),
        Value::Float(n) => {
            if !n.is_finite() {
                return Err("cannot stringify non-finite Float".to_string());
            }
            Ok(toml::Value::Float(*n))
        }
        Value::String(s) => Ok(toml::Value::String(s.clone())),
        Value::Array(items) => {
            let items = items.borrow();
            let mut out = Vec::new();
            for item in items.iter() {
                out.push(value_to_toml(item, depth + 1)?);
            }
            Ok(toml::Value::Array(out))
        }
        Value::Map(_) | Value::Struct(_) => Ok(toml::Value::Table(value_to_table(v, depth)?)),
        _ => Err("cannot stringify value as TOML".to_string()),
    }
}
