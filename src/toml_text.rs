use anyhow::{anyhow, bail, Result};
use toml::{Table, Value};

pub fn parse_toml(text: &str, label: &str) -> Result<Table> {
    text.parse::<Table>()
        .map_err(|error| anyhow!("{label}: {error}"))
}

pub fn as_map(value: Option<&Value>) -> Table {
    match value {
        Some(Value::Table(table)) => table.clone(),
        _ => Table::new(),
    }
}

pub fn ensure_newline(text: &str) -> String {
    if text.ends_with('\n') {
        text.to_string()
    } else {
        format!("{text}\n")
    }
}

pub fn strip_hash_region(text: &str, id: &str) -> Result<String> {
    let begin = format!("# harness:begin {id}");
    let end = format!("# harness:end {id}");
    let Some(start) = text.find(&begin) else {
        return Ok(text.to_string());
    };
    let Some(stop) = text[start..].find(&end).map(|index| start + index) else {
        bail!("Marker \"{end}\" for region \"{id}\" not found");
    };
    let tail = match text[stop..].find('\n') {
        Some(index) => &text[stop + index + 1..],
        None => "",
    };
    Ok(format!("{}{}", &text[..start], tail))
}

pub fn replace_hash_region(text: &str, id: &str, content: &str) -> Result<String> {
    let begin = format!("# harness:begin {id}");
    let end = format!("# harness:end {id}");
    let Some(start) = text.find(&begin) else {
        return Ok(format!("{}\n{content}\n", ensure_newline(text)));
    };
    let Some(stop) = text[start..].find(&end).map(|index| start + index) else {
        bail!("Marker \"{end}\" for region \"{id}\" not found");
    };
    let tail = match text[stop..].find('\n') {
        Some(index) => &text[stop + index + 1..],
        None => "",
    };
    Ok(format!("{}{content}\n{}", &text[..start], tail))
}

fn tools_line_end(text: &str) -> Option<usize> {
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        let bare = line.strip_suffix('\n').unwrap_or(line);
        let trimmed = bare.trim_end_matches([' ', '\t']);
        if trimmed == "[tools]" {
            return Some(offset + trimmed.len());
        }
        offset += line.len();
    }
    None
}

pub fn insert_tools_region(text: &str, content: &str) -> Result<String> {
    if text.contains("# harness:begin tools") {
        return replace_hash_region(text, "tools", content);
    }
    if let Some(index) = tools_line_end(text) {
        return Ok(format!("{}\n{content}{}", &text[..index], &text[index..]));
    }
    Ok(format!("{}\n[tools]\n{content}\n", ensure_newline(text)))
}

pub fn toml_key(key: &str) -> String {
    let bare = !key.is_empty()
        && key
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-');
    if bare {
        key.to_string()
    } else {
        json_string(key)
    }
}

pub fn json_string(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch {
            '"' => {
                out.push('\\');
                out.push('"');
            }
            '\\' => {
                out.push('\\');
                out.push('\\');
            }
            '\n' => {
                out.push('\\');
                out.push('n');
            }
            '\r' => {
                out.push('\\');
                out.push('r');
            }
            '\t' => {
                out.push('\\');
                out.push('t');
            }
            '\u{0008}' => {
                out.push('\\');
                out.push('b');
            }
            '\u{000c}' => {
                out.push('\\');
                out.push('f');
            }
            ch if (ch as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", ch as u32)),
            ch => out.push(ch),
        }
    }
    out.push('"');
    out
}

pub fn toml_value(value: &Value) -> Result<String> {
    match value {
        Value::String(text) => Ok(json_string(text)),
        Value::Integer(number) => Ok(number.to_string()),
        Value::Float(number) => Ok(format!("{number}")),
        Value::Boolean(flag) => Ok(flag.to_string()),
        Value::Datetime(time) => Ok(time.to_string()),
        Value::Array(items) => {
            if items.is_empty() {
                return Ok("[]".to_string());
            }
            let rendered = items.iter().map(toml_value).collect::<Result<Vec<_>>>()?;
            Ok(format!("[ {} ]", rendered.join(", ")))
        }
        Value::Table(table) => {
            let rendered = table
                .iter()
                .map(|(key, item)| Ok(format!("{} = {}", toml_key(key), toml_value(item)?)))
                .collect::<Result<Vec<_>>>()?;
            Ok(format!("{{ {} }}", rendered.join(", ")))
        }
    }
}

pub fn serialize_tools(tools: &Table) -> Result<String> {
    let mut keys: Vec<&String> = tools.keys().collect();
    keys.sort();
    let mut lines = Vec::new();
    for key in keys {
        lines.push(format!("{} = {}", toml_key(key), toml_value(&tools[key])?));
    }
    Ok(format!(
        "# harness:begin tools\n{}\n# harness:end tools",
        lines.join("\n")
    ))
}

pub fn serialize_tasks(tasks: &Table) -> Result<String> {
    if tasks.is_empty() {
        return Ok(String::new());
    }
    let mut sections = Vec::new();
    for (name, value) in tasks {
        let table = match value {
            Value::Table(table) => table,
            _ => bail!("Task {name} is not a table"),
        };
        let mut lines = vec![format!("[tasks.{}]", toml_key(name))];
        for (key, item) in table {
            lines.push(format!("{} = {}", toml_key(key), toml_value(item)?));
        }
        sections.push(lines.join("\n"));
    }
    Ok(format!(
        "# harness:begin tasks\n{}\n# harness:end tasks",
        sections.join("\n\n")
    ))
}

pub fn substitute_dir(value: &Value, dir: &str) -> Value {
    match value {
        Value::String(text) => Value::String(text.replace("{{dir}}", dir)),
        Value::Array(items) => {
            Value::Array(items.iter().map(|item| substitute_dir(item, dir)).collect())
        }
        Value::Table(table) => {
            let mut result = Table::new();
            for (key, item) in table {
                result.insert(key.clone(), substitute_dir(item, dir));
            }
            Value::Table(result)
        }
        other => other.clone(),
    }
}
