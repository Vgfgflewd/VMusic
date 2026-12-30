# VMusic

Русскоязычный музыкальный клиент для Windows на Tauri 2, Svelte 5 и Rust.

## Возможности прототипа
- Тёмный интерфейс на русском языке.
- Поиск треков через публичный Audius Discovery API.
- Потоковое воспроизведение доступных треков.
- Локальная сессия избранного и недавно прослушанного (пока в памяти приложения).

## Требования для локальной сборки
- Node.js 20+
- Rust stable (rustup + Cargo)
- Microsoft C++ Build Tools
- WebView2 Runtime (обычно уже установлен в Windows 10/11)

## Запуск в режиме разработки
```powershell
npm install
npm run dev
```
Для запуска именно в окне Tauri:
```powershell
npx tauri dev
```

## Сборка установщика Windows
```powershell
npm run build
npx tauri build
```
Установщики появятся в `src-tauri/target/release/bundle/`.

## Примечания
VMusic использует Audius как первый интеграционный источник. Доступность каталога и отдельных потоков зависит от API и прав, установленных правообладателями. Это независимый проект, не связанный со Spotify или Audius.


## Сборка без установки Rust на компьютере пользователя
В репозитории есть GitHub Actions workflow `.github/workflows/build-windows.yml`.
После загрузки проекта в GitHub откройте вкладку **Actions**, выберите **Build VMusic for Windows** и нажмите **Run workflow**. Готовые `.exe` и `.msi` будут доступны в Artifacts завершённого запуска.
