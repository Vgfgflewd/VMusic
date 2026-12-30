#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            save_yandex_token,
            has_yandex_token,
            delete_yandex_token
        ])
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
