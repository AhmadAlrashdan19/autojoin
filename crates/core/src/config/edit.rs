use anyhow::{Context, Result, anyhow};
use toml_edit::{Array, DocumentMut, Item, Table, Value, value};

use super::meeting::Meeting;

fn parse(content: &str) -> Result<DocumentMut> {
    content
        .parse::<DocumentMut>()
        .context("This TOML content is invalid")
}

/// Set one key in `[configurations]`, keeping the old inline comment.
pub fn set_setting_in_toml(content: &str, key: &str, new: Value) -> Result<String> {
    let mut doc = parse(content)?;
    let item = doc
        .get_mut("configurations")
        .ok_or_else(|| anyhow!("'configurations' table does not exist"))?;
    let table = item
        .as_table_mut()
        .ok_or_else(|| anyhow!("'configurations' must be a [configurations] table"))?;

    let old_decor = table
        .get(key)
        .and_then(|i| i.as_value())
        .map(|v| v.decor().clone());
    let mut new_value = new;
    if let Some(d) = old_decor {
        *new_value.decor_mut() = d;
    }
    table[key] = Item::Value(new_value);
    Ok(doc.to_string())
}

pub fn set_browser_in_toml(content: &str, browser: &str) -> Result<String> {
    set_setting_in_toml(content, "browser", Value::from(browser))
}

fn meeting_index(arr: &toml_edit::ArrayOfTables, name: &str) -> Option<usize> {
    arr.iter().position(|t| {
        t.get("name")
            .and_then(|v| v.as_str())
            .is_some_and(|n| n.eq_ignore_ascii_case(name))
    })
}

/// Update the meeting with the same name (case-insensitive), or append a new one.
pub fn upsert_meeting_in_toml(content: &str, m: &Meeting) -> Result<String> {
    let mut doc = parse(content)?;
    let arr = doc
        .entry("meetings")
        .or_insert(Item::ArrayOfTables(Default::default()))
        .as_array_of_tables_mut()
        .ok_or_else(|| anyhow!("'meetings' must be [[meetings]] entries"))?;

    let idx = match meeting_index(arr, &m.name) {
        Some(i) => i,
        None => {
            arr.push(Table::new());
            arr.len() - 1
        }
    };
    let table = arr.get_mut(idx).expect("index just computed");

    let days: Array = m.days.iter().map(String::as_str).collect();
    table["name"] = value(m.name.as_str());
    table["link"] = value(m.link.as_str());
    table["days"] = value(days);
    table["time"] = value(m.time.as_str());
    match m.stay_minutes {
        Some(s) => table["stay_minutes"] = value(s as i64),
        None => {
            table.remove("stay_minutes");
        }
    }
    Ok(doc.to_string())
}

pub fn remove_meeting_in_toml(content: &str, name: &str) -> Result<String> {
    let mut doc = parse(content)?;
    let arr = doc
        .get_mut("meetings")
        .and_then(|i| i.as_array_of_tables_mut())
        .ok_or_else(|| anyhow!("No [[meetings]] in config"))?;
    let idx = meeting_index(arr, name).ok_or_else(|| anyhow!("No meeting named '{name}'"))?;
    arr.remove(idx);
    Ok(doc.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn configurations_is_not_a_table() {
        let content = r#"configurations = { home_url = "https://team.net" }"#;
        let err = set_browser_in_toml(content, "helium").unwrap_err();
        assert!(err.to_string().contains("must be a"));
    }

    #[test]
    fn key_is_exist() {
        let content = r#"
            [configurations]
            home_url = "https://team.net"
            email = "user@comp.met"
            browser = "brave"   # brave | chrome | chromium | edge | vivaldi | /full/path
            stay_minutes = 60
"#;
        let doc = set_browser_in_toml(content, "helium");
        assert_eq!(
            doc.unwrap(),
            r#"
            [configurations]
            home_url = "https://team.net"
            email = "user@comp.met"
            browser = "helium"   # brave | chrome | chromium | edge | vivaldi | /full/path
            stay_minutes = 60
"#
        );
    }

    #[test]
    fn key_does_not_exist() {
        let content = r#"
            [configurations]
            home_url = "https://team.net"
            email = "user@comp.met"
            #  browser = "brave"   # brave | chrome | chromium | edge | vivaldi | /full/path
            stay_minutes = 60

            [[meetings]]
            name = "math"
            link = "https://team.net"
            days = ["Mon", "Wed"]
            time = "17:25"

"#;
        let doc = set_browser_in_toml(content, "helium").unwrap();
        println!("{doc}");
        assert!(doc.contains(r#"browser = "helium""#));
        assert!(doc.contains(r#"# brave | chrome | chromium | edge | vivaldi | /full/path"#));
        assert!(doc.contains(r#"stay_minutes = 60"#));
        assert!(doc.contains(
            r#"browser = "helium"

            [[meetings]]"#
        ));
    }

    #[test]
    fn table_does_not_exist() {
        let content = r#"
            [[meetings]]
            name = "math"
            link = "https://team.net"
            days = ["Mon", "Wed"]
            time = "17:25"
"#;
        let doc = set_browser_in_toml(content, "helium");
        assert!(doc.is_err());
    }

    #[test]
    fn upsert_and_remove_meeting() {
        let content = "[configurations]\nhome_url = \"https://t.net\"\nemail = \"a@b.c\"\n";
        let m = Meeting {
            name: "math".into(),
            link: "https://t.net/x".into(),
            days: vec!["Mon".into(), "Wed".into()],
            time: "17:30".into(),
            stay_minutes: Some(60),
        };
        let added = upsert_meeting_in_toml(content, &m).unwrap();
        assert!(added.contains(r#"name = "math""#));

        let m2 = Meeting { time: "18:00".into(), stay_minutes: None, ..m };
        let updated = upsert_meeting_in_toml(&added, &m2).unwrap();
        assert!(updated.contains(r#"time = "18:00""#));
        assert!(!updated.contains("stay_minutes"));
        assert_eq!(updated.matches("[[meetings]]").count(), 1);

        let removed = remove_meeting_in_toml(&updated, "MATH").unwrap();
        assert!(!removed.contains(r#"name = "math""#));
    }
}