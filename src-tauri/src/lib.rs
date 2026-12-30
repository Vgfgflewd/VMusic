use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            save_yandex_token,
            has_yandex_token,
            delete_yandex_token,
            save_soundcloud_keys,
            has_soundcloud_keys,
            delete_soundcloud_keys,])
        .run(tauri::generate_context!())
        .expect("Не удалось запустить VMusic");
}

// Токен хранится в системном хранилище учётных данных Windows,
// а не в localStorage, настройках приложения или GitHub.
const YANDEX_CREDENTIAL_SERVICE: &str = "VMusic";
const YANDEX_CREDENTIAL_USER: &str = "yandex_music_token";

#[tauri::command]
fn save_yandex_token(token: String) -> Result<(), String> {
    let cleaned = token.trim();
    if cleaned.is_empty() {
        return Err("Токен не может быть пустым.".into());
    }
    if cleaned.len() > 8192 {
        return Err("Токен имеет недопустимую длину.".into());
    }
    let entry = keyring::Entry::new(YANDEX_CREDENTIAL_SERVICE, YANDEX_CREDENTIAL_USER)
        .map_err(|e| format!("Не удалось открыть хранилище Windows: {e}"))?;
    entry.set_password(cleaned)
        .map_err(|e| format!("Не удалось безопасно сохранить токен: {e}"))
}

#[tauri::command]
fn has_yandex_token() -> Result<bool, String> {
    let entry = keyring::Entry::new(YANDEX_CREDENTIAL_SERVICE, YANDEX_CREDENTIAL_USER)
        .map_err(|e| format!("Не удалось открыть хранилище Windows: {e}"))?;
    match entry.get_password() {
        Ok(value) => Ok(!value.is_empty()),
        Err(keyring::Error::NoEntry) => Ok(false),
        Err(e) => Err(format!("Не удалось проверить хранилище Windows: {e}")),
    }
}

#[tauri::command]
fn delete_yandex_token() -> Result<(), String> {
    let entry = keyring::Entry::new(YANDEX_CREDENTIAL_SERVICE, YANDEX_CREDENTIAL_USER)
        .map_err(|e| format!("Не удалось открыть хранилище Windows: {e}"))?;
    match entry.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(format!("Не удалось удалить токен: {e}")),
    }
}


// SoundCloud credentials are stored separately in Windows Credential Manager.
const SOUNDCLOUD_CREDENTIAL_SERVICE: &str = "VMusic";
const SOUNDCLOUD_CLIENT_ID_USER: &str = "soundcloud_client_id";
const SOUNDCLOUD_CLIENT_SECRET_USER: &str = "soundcloud_client_secret";

#[tauri::command]
fn save_soundcloud_keys(client_id: String, client_secret: String) -> Result<(), String> {
    let id = client_id.trim();
    let secret = client_secret.trim();
    if id.is_empty() || secret.is_empty() {
        return Err("Укажи и Client ID, и Client Secret.".into());
    }
    if id.len() > 4096 || secret.len() > 8192 {
        return Err("Одно из значений имеет недопустимую длину.".into());
    }
    let id_entry = keyring::Entry::new(SOUNDCLOUD_CREDENTIAL_SERVICE, SOUNDCLOUD_CLIENT_ID_USER)
        .map_err(|e| format!("Не удалось открыть хранилище Windows: {e}"))?;
    let secret_entry = keyring::Entry::new(SOUNDCLOUD_CREDENTIAL_SERVICE, SOUNDCLOUD_CLIENT_SECRET_USER)
        .map_err(|e| format!("Не удалось открыть хранилище Windows: {e}"))?;
    id_entry.set_password(id)
        .map_err(|e| format!("Не удалось сохранить Client ID: {e}"))?;
    secret_entry.set_password(secret)
        .map_err(|e| format!("Не удалось сохранить Client Secret: {e}"))
}

#[tauri::command]
fn has_soundcloud_keys() -> Result<bool, String> {
    let id_entry = keyring::Entry::new(SOUNDCLOUD_CREDENTIAL_SERVICE, SOUNDCLOUD_CLIENT_ID_USER)
        .map_err(|e| format!("Не удалось открыть хранилище Windows: {e}"))?;
    let secret_entry = keyring::Entry::new(SOUNDCLOUD_CREDENTIAL_SERVICE, SOUNDCLOUD_CLIENT_SECRET_USER)
        .map_err(|e| format!("Не удалось открыть хранилище Windows: {e}"))?;
    let id_ok = id_entry.get_password().map(|v| !v.is_empty()).unwrap_or(false);
    let secret_ok = secret_entry.get_password().map(|v| !v.is_empty()).unwrap_or(false);
    Ok(id_ok && secret_ok)
}

#[tauri::command]
fn delete_soundcloud_keys() -> Result<(), String> {
    for user in [SOUNDCLOUD_CLIENT_ID_USER, SOUNDCLOUD_CLIENT_SECRET_USER] {
        let entry = keyring::Entry::new(SOUNDCLOUD_CREDENTIAL_SERVICE, user)
            .map_err(|e| format!("Не удалось открыть хранилище Windows: {e}"))?;
        match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => {},
            Err(e) => return Err(format!("Не удалось удалить ключ SoundCloud: {e}")),
        }
    }
    Ok(())
}
