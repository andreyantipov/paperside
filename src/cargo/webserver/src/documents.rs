//! The lists that the app shows and edits, as JSON.

use serde_json::{Value as Json, json};

use crate::{Catalog, Host, NewValue, Setting, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Document {
    Status,
    Settings,
    Wifi,
    Catalogs,
}

pub fn read(document: Document, host: &mut dyn Host) -> Json {
    match document {
        Document::Status => json!({
            "version": host.version(),
            "battery": host.battery(),
            "network": host.network(),
            "book": host.reading(),
            "secure": host.secure_address(),
        }),
        Document::Settings => {
            let mut settings = Vec::new();
            host.settings(&mut |setting| {
                settings.push(describe(setting));
                None
            });
            settings.into()
        }
        Document::Wifi => host
            .networks()
            .into_iter()
            .enumerate()
            .map(
                |(index, network)| json!({ "index": index, "ssid": network.ssid, "hasPassword": network.has_password }),
            )
            .collect(),
        Document::Catalogs => host
            .catalogs()
            .into_iter()
            .enumerate()
            .map(|(index, catalog)| {
                json!({
                    "index": index,
                    "name": catalog.name,
                    "url": catalog.url,
                    "username": catalog.username,
                    // Passwords are only ever written here.
                    "hasPassword": !catalog.password.is_empty(),
                })
            })
            .collect(),
    }
}

fn describe(setting: Setting) -> Json {
    let mut entry = match setting.value {
        Value::Toggle(value) => json!({ "type": "toggle", "value": value }),
        Value::Choice { value, options } => json!({ "type": "enum", "value": value, "options": options }),
        Value::Number { value, min, max, step } => {
            json!({ "type": "value", "value": value, "min": min, "max": max, "step": step })
        }
        Value::Text { value, .. } => json!({ "type": "text", "value": value }),
    };
    entry["key"] = setting.key.into();
    entry["name"] = setting.name.into();
    entry["category"] = setting.category.into();
    entry["locked"] = setting.locked.into();
    entry
}

/// Adds an entry, or changes the settings that are named. The error is for the person using the app.
pub fn update(document: Document, json: &[u8], host: &mut dyn Host) -> Result<(), String> {
    let change = object(json)?;
    let text = |name: &str| change[name].as_str().unwrap_or_default().to_owned();
    match document {
        Document::Status => Err("Not possible here".into()),
        Document::Settings => update_settings(&change, host),
        Document::Wifi => {
            let ssid = text("ssid");
            check(!ssid.is_empty(), "The network needs a name")?;
            check(host.add_network(&ssid, &text("password")), "There is no room for another network")
        }
        Document::Catalogs => {
            let catalog = Catalog {
                name: text("name"),
                url: text("url"),
                username: text("username"),
                password: text("password"),
            };
            check(!catalog.url.is_empty(), "The catalog needs an address")?;
            check(host.add_catalog(&catalog), "There is no room for another catalog")
        }
    }
}

pub fn delete(document: Document, json: &[u8], host: &mut dyn Host) -> Result<(), String> {
    let index = object(json)?["index"].as_u64().and_then(|index| usize::try_from(index).ok());
    match document {
        Document::Wifi => check(index.is_some_and(|at| host.remove_network(at)), "There is no such network"),
        Document::Catalogs => check(index.is_some_and(|at| host.remove_catalog(at)), "There is no such catalog"),
        Document::Status | Document::Settings => Err("Not possible here".into()),
    }
}

fn update_settings(change: &Json, host: &mut dyn Host) -> Result<(), String> {
    let mut found = Vec::new();
    let mut result = Ok(());
    host.settings(&mut |setting| {
        let next = change.get(&setting.key)?;
        found.push(setting.key.clone());
        if setting.locked {
            result = Err(format!("{}: the side switch sets it", setting.name));
            return None;
        }
        let value = accept(&setting.value, next);
        if value.is_none() {
            result = Err(format!("{}: this value cannot be used", setting.name));
        }
        value
    });
    host.save_settings();
    let known = change.as_object().is_none_or(|change| change.keys().all(|key| found.contains(key)));
    result.and(check(known, "There is no such setting"))
}

/// The new value, if it fits the setting.
fn accept(setting: &Value, next: &Json) -> Option<NewValue> {
    let (min, max) = match setting {
        Value::Text { most, .. } => {
            let text = next.as_str()?;
            let fits = most.is_none_or(|most| text.len() <= most && !text.contains('\0'));
            return fits.then(|| NewValue::Text(text.into()));
        }
        Value::Toggle(_) => (0, 1),
        Value::Choice { options, .. } => (0, options.len() as i64 - 1),
        Value::Number { min, max, .. } => ((*min).into(), (*max).into()),
    };
    let number = next.as_i64()?;
    (min..=max).contains(&number).then_some(NewValue::Number(number as i32))
}

fn object(json: &[u8]) -> Result<Json, String> {
    serde_json::from_slice(json).ok().filter(Json::is_object).ok_or_else(|| "Bad request".into())
}

fn check(ok: bool, message: &str) -> Result<(), String> {
    if ok { Ok(()) } else { Err(message.into()) }
}
