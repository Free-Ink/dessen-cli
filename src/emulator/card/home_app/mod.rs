//! CrossPoint's settings file, and the two settings that open a dessen app
//! at boot instead of the firmware's Home.

use serde_json::{Map, Value};

use crate::emulator::card::error::CardError;

pub const SETTINGS_PATH: &str = "/.crosspoint/settings.json";
const HOME_APP_KEY: &str = "customHomeApp";
const PLUGINS_KEY: &str = "pluginsEnabled";

/// `settings` (a card's settings.json, or `None` when it has none) with
/// `app_path` as the home app and plugins on; every other setting stays as
/// it was, in its order.
///
/// # Errors
///
/// [`CardError::InvalidSettings`] when `settings` is not a JSON object.
pub fn with_home_app(settings: Option<&[u8]>, app_path: &str) -> Result<Vec<u8>, CardError> {
    let mut object = match settings {
        None => Map::new(),
        Some(bytes) => match serde_json::from_slice(bytes) {
            Ok(Value::Object(object)) => object,
            Ok(_) => return Err(CardError::InvalidSettings("not a JSON object".to_owned())),
            Err(error) => return Err(CardError::InvalidSettings(error.to_string())),
        },
    };
    object.insert(HOME_APP_KEY.to_owned(), Value::from(app_path));
    object.insert(PLUGINS_KEY.to_owned(), Value::from(1));
    serde_json::to_vec(&object).map_err(|error| CardError::InvalidSettings(error.to_string()))
}

#[cfg(test)]
mod tests;
