use jni::{JValue, JavaVM, jni_sig, jni_str, objects::JObject};
use std::{
    path::{Path, PathBuf},
    sync::{
        OnceLock,
        atomic::{AtomicBool, Ordering},
    },
};
use tenchu_assets::Result;
use winit::platform::android::activity::AndroidApp;

static DATA: OnceLock<PathBuf> = OnceLock::new();
static APP: OnceLock<AndroidApp> = OnceLock::new();
static PRESENTED: AtomicBool = AtomicBool::new(false);
static LAUNCHER_MANAGED: AtomicBool = AtomicBool::new(false);

pub(crate) fn launcher_managed() -> bool {
    LAUNCHER_MANAGED.load(Ordering::Relaxed)
}

pub fn graphics_backend() -> wgpu::Backends {
    match data_dir()
        .ok()
        .and_then(|root| std::fs::read_to_string(root.join("graphics-backend.txt")).ok())
        .as_deref()
        .map(str::trim)
    {
        Some("opengl") => wgpu::Backends::GL,
        Some("vulkan") => wgpu::Backends::VULKAN,
        _ => wgpu::Backends::VULKAN | wgpu::Backends::GL,
    }
}

pub fn startup_log(message: &str) {
    use std::io::Write;
    if let Ok(root) = data_dir()
        && let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(root.join("startup-log.txt"))
    {
        let _ = writeln!(file, "{message}");
    }
}

pub fn graphics_stage(message: &str) {
    if !PRESENTED.load(Ordering::Relaxed) {
        startup_log(message);
    }
}

pub fn first_frame() {
    if !PRESENTED.swap(true, Ordering::Relaxed) {
        startup_log("First frame presented successfully");
    }
}

pub fn data_dir() -> Result<&'static Path> {
    DATA.get()
        .map(PathBuf::as_path)
        .ok_or_else(|| "Android data directory unavailable".into())
}

fn activity(
    call: impl FnOnce(&mut jni::Env<'_>, &JObject<'_>) -> jni::errors::Result<()>,
) -> Result<()> {
    let app = APP.get().ok_or("Android activity unavailable")?;
    // AndroidApp owns the activity reference; the application context is not an Activity.
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) };
    vm.attach_current_thread(|env| {
        let raw = app.activity_as_ptr() as jni::sys::jobject;
        let activity = unsafe { env.as_cast_raw::<JObject>(&raw)? };
        call(env, &activity)
    })
    .map_err(|e| {
        eprintln!("Android activity call failed: {e}");
        e.to_string()
    })
}

pub fn show_error(error: &str) {
    startup_log(&format!("Error: {error}"));
    eprintln!("Tenchu: {error}");
    if let Err(error) = activity(|env, activity| {
        let text = env.new_string(error)?;
        env.call_method(
            activity,
            jni_str!("showError"),
            jni_sig!("(Ljava/lang/String;)V"),
            &[JValue::Object(&text)],
        )?;
        Ok(())
    }) {
        eprintln!("Android error dialog: {error}");
    }
}

pub fn preparing_graphics(preparing: bool) {
    if let Err(error) = activity(|env, activity| {
        env.call_method(
            activity,
            jni_str!("preparingGraphics"),
            jni_sig!("(Z)V"),
            &[JValue::Bool(preparing)],
        )?;
        Ok(())
    }) {
        eprintln!("Android graphics dialog: {error}");
    }
}

#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    let _ = APP.set(app.clone());
    let mut guard = None;
    let result = (|| {
        let root = app
            .internal_data_path()
            .ok_or("Android data directory unavailable")?;
        let _ = DATA.set(root.clone());
        let _ = std::fs::write(root.join("startup-log.txt"), "");
        startup_log(&crate::diagnostics::build().to_string());
        startup_log(&format!(
            "Startup Unix ms: {}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis()
        ));
        let previous_hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            startup_log(&format!(
                "Panic: {info}\n{}",
                std::backtrace::Backtrace::force_capture()
            ));
            previous_hook(info);
        }));
        guard = crate::diagnostics::crash::start();
        std::env::set_current_dir(&root).map_err(|e| e.to_string())?;
        let mut name = "disc-path.txt";
        activity(|env, activity| {
            LAUNCHER_MANAGED.store(
                env.call_method(activity, jni_str!("launcherManaged"), jni_sig!("()Z"), &[])?
                    .z()?,
                Ordering::Relaxed,
            );
            if env
                .call_method(activity, jni_str!("launchDarkness"), jni_sig!("()Z"), &[])?
                .z()?
            {
                name = "darkness-path.txt";
            } else if env
                .call_method(activity, jni_str!("launchKurenai"), jni_sig!("()Z"), &[])?
                .z()?
            {
                name = "kurenai-path.txt";
            } else if env
                .call_method(activity, jni_str!("launchTaizen"), jni_sig!("()Z"), &[])?
                .z()?
            {
                name = "taizen-path.txt";
            } else if env
                .call_method(activity, jni_str!("launchTenchu2"), jni_sig!("()Z"), &[])?
                .z()?
            {
                name = "tenchu2-japan-path.txt";
            }
            Ok(())
        })?;
        let disc = std::fs::read_to_string(root.join(name))
            .map_err(|e| format!("Import your disc in the launcher: {e}"))?;
        let path = PathBuf::from(disc.trim());
        if name == "tenchu2-japan-path.txt" {
            startup_log("Opening Japanese Tenchu 2");
            let crate::startup::Game::Tenchu2(disc) = crate::startup::open_game(&path)? else {
                return Err("Import Japanese Tenchu 2 (SLPS-030.40) in the launcher".into());
            };
            return crate::window::desktop::run_tenchu2(
                path,
                disc,
                tenchu_core::ai::Difficulty::Normal,
                false,
                crate::window::android_events(app)?,
            );
        }
        if name == "taizen-path.txt" {
            startup_log("Opening Tenchu Shinobi Taizen");
            let crate::startup::Game::Taizen(assets) = crate::startup::open_game(&path)? else {
                return Err("Import Shinobi Taizen (ULJS-00018) in the launcher".into());
            };
            return crate::window::taizen::run_with_loop(
                &path,
                assets,
                Default::default(),
                crate::window::android_events(app)?,
            );
        }
        if name == "kurenai-path.txt" {
            startup_log("Opening Japanese Tenchu Kurenai");
            let crate::startup::Game::Kurenai(assets) = crate::startup::open_game(&path)? else {
                return Err("Import Tenchu Kurenai (SLPS-25384) in the launcher".into());
            };
            return crate::window::kurenai::run_with_loop(
                &path,
                *assets,
                Default::default(),
                crate::window::android_events(app)?,
            );
        }
        if name == "darkness-path.txt" {
            startup_log("Opening Return from Darkness disc image");
            let disc = crate::source::open_disc(&path)?;
            tenchu_rfd::verify(&disc)?;
            return crate::window::darkness::run_with_loop(
                path,
                disc,
                false,
                crate::window::android_events(app)?,
            );
        }
        startup_log("Opening Gaisen disc");
        let assets = crate::startup::open(&path)?;
        startup_log("Disc verified; starting window and graphics");
        crate::window::run(
            assets,
            Default::default(),
            &path,
            None,
            None,
            crate::window::Startup {
                android: Some(app),
                ..Default::default()
            },
        )
    })();
    if let Some(run) = guard {
        run.finish();
    }
    if let Err(error) = result {
        show_error(&error);
    }
}

pub fn import(kind: &str) -> Result<()> {
    file_request(kind, "", "", false)
}

pub fn export(name: &str, bytes: &[u8]) -> Result<()> {
    let path = data_dir()?.join("exports").join(name);
    crate::storage::atomic_write(&path, bytes)?;
    file_request("export", &path.to_string_lossy(), name, true)
}

fn file_request(kind: &str, path: &str, name: &str, export: bool) -> Result<()> {
    activity(|env, activity| {
        let kind = env.new_string(kind)?;
        let path = env.new_string(path)?;
        let name = env.new_string(name)?;
        env.call_method(
            activity,
            jni_str!("fileRequest"),
            jni_sig!("(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Z)V"),
            &[
                JValue::Object(&kind),
                JValue::Object(&path),
                JValue::Object(&name),
                JValue::Bool(export),
            ],
        )?;
        Ok(())
    })
}

#[derive(serde::Deserialize)]
pub struct FileResponse {
    pub kind: String,
    pub path: Option<PathBuf>,
    pub name: Option<String>,
    pub error: Option<String>,
}

pub fn poll_file() -> Option<Result<FileResponse>> {
    let path = data_dir().ok()?.join("file-response.json");
    match std::fs::read(&path) {
        Ok(bytes) => {
            let _ = std::fs::remove_file(path);
            Some(serde_json::from_slice(&bytes).map_err(|e| e.to_string()))
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => Some(Err(error.to_string())),
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_org_tenchu_nativeport_LauncherActivity_discFiles<'local>(
    mut env: jni::EnvUnowned<'local>,
    _class: jni::objects::JClass<'local>,
    path: jni::objects::JString<'local>,
) -> jni::objects::JObjectArray<'local, jni::objects::JString<'local>> {
    env.with_env(|env| -> jni::errors::Result<_> {
        let read = || -> Result<Vec<String>> {
            let cue = std::fs::read_to_string(path.to_string()).map_err(|e| e.to_string())?;
            tenchu_assets::cue::data_track(&cue)?;
            Ok(tenchu_assets::cue::binary_files(&cue)?
                .into_iter()
                .map(str::to_owned)
                .collect())
        };
        let files = match read() {
            Ok(files) => files,
            Err(error) => {
                return env
                    .throw_new(
                        jni_str!("java/io/IOException"),
                        jni::strings::JNIString::from(error),
                    )
                    .map(|()| jni::objects::JObjectArray::<jni::objects::JString>::null());
            }
        };
        let array = jni::objects::JObjectArray::<jni::objects::JString>::new(
            env,
            files.len(),
            jni::objects::JString::null(),
        )?;
        for (index, file) in files.iter().enumerate() {
            let name = env.new_string(file)?;
            array.set_element(env, index, &name)?;
        }
        Ok(array)
    })
    .resolve::<jni::errors::ThrowRuntimeExAndDefault>()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_org_tenchu_nativeport_LauncherActivity_discStorage<'local>(
    mut env: jni::EnvUnowned<'local>,
    _class: jni::objects::JClass<'local>,
    root: jni::objects::JString<'local>,
    operation: jni::objects::JString<'local>,
    argument: jni::objects::JString<'local>,
) -> jni::objects::JString<'local> {
    env.with_env(|env| -> jni::errors::Result<_> {
        let _ = DATA.set(PathBuf::from(root.to_string()));
        let action = || -> Result<String> {
            match operation.to_string().as_str() {
                "list" => {
                    return serde_json::to_string(&crate::disc_storage::list()?)
                        .map_err(|e| e.to_string());
                }
                "remove" => {
                    let selection: serde_json::Value =
                        serde_json::from_str(&argument.to_string()).map_err(|e| e.to_string())?;
                    let entry = crate::disc_storage::list()?
                        .into_iter()
                        .find(|entry| {
                            serde_json::to_value(entry).is_ok_and(|value| value == selection)
                        })
                        .ok_or("Disc storage changed. Refresh and try again.")?;
                    entry.remove()?;
                }
                "replaced" => {
                    crate::disc_storage::discard_previous(Path::new(&argument.to_string()))
                }
                _ => return Err("Unknown disc storage operation".into()),
            }
            Ok(String::new())
        };
        match action() {
            Ok(result) => env.new_string(result),
            Err(error) => env
                .throw_new(
                    jni_str!("java/io/IOException"),
                    jni::strings::JNIString::from(error),
                )
                .map(|()| jni::objects::JString::null()),
        }
    })
    .resolve::<jni::errors::ThrowRuntimeExAndDefault>()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_org_tenchu_nativeport_LauncherActivity_prepareDisc<'local>(
    mut env: jni::EnvUnowned<'local>,
    _class: jni::objects::JClass<'local>,
    root: jni::objects::JString<'local>,
    path: jni::objects::JString<'local>,
    tenchu2: jni::sys::jboolean,
) -> jni::objects::JObjectArray<'local, jni::objects::JString<'local>> {
    env.with_env(|env| -> jni::errors::Result<_> {
        let _ = DATA.set(PathBuf::from(root.to_string()));
        let input = PathBuf::from(path.to_string());
        let mut resource_only = None;
        let mut check = || -> Result<(PathBuf, &'static str)> {
            let path = crate::source::resolve_disc(&input)?
                .canonicalize()
                .map_err(|e| e.to_string())?;
            let preference = if tenchu2 {
                let disc = crate::source::open_disc(&path)?;
                if tenchu_assets::tenchu1::Edition::detect(&disc).is_ok() {
                    let edition = crate::tenchu1::discs::connect(&path)?;
                    return Ok((
                        path,
                        match edition {
                            tenchu_assets::tenchu1::Edition::Demo => "demo-path",
                            tenchu_assets::tenchu1::Edition::Rittai => "rnk-path",
                            tenchu_assets::tenchu1::Edition::StealthAssassinsUs => "sa-us-path",
                            tenchu_assets::tenchu1::Edition::StealthAssassinsEurope => "sa-eu-path",
                        },
                    ));
                }
                if disc.find("UMD_DATA.BIN").is_ok() {
                    if tenchu_taizen::Localization::recognizes(&disc) {
                        tenchu_taizen::Localization::open(disc)?;
                        crate::startup::save_path(
                            &crate::storage::UserFile::Assassins.path()?,
                            &path,
                        )?;
                        return Ok((path, "assassins-path"));
                    }
                    tenchu_taizen::Assets::open(disc)?;
                    crate::startup::save_path(&crate::storage::UserFile::Taizen.path()?, &path)?;
                    return Ok((path, crate::startup::Destination::Taizen.android_key()));
                }
                if crate::startup::is_kurenai(&disc) {
                    crate::startup::connect_kurenai(&path, disc)?;
                    return Ok((path, crate::startup::Destination::Kurenai.android_key()));
                }
                if tenchu_assets::darkness::supports(&disc) {
                    crate::darkness::connect(&path)?;
                    if disc.is_xbox() {
                        resource_only = tenchu_rfd::verify(&disc).err();
                    }
                    return Ok((
                        path,
                        if disc.is_xbox() {
                            "darkness-path"
                        } else {
                            "wrath-path"
                        },
                    ));
                }
                tenchu_assets::tenchu2::level::Level::available(&disc)?;
                tenchu_assets::tenchu2::layout::Layout::available(&disc)?;
                let edition = tenchu_assets::tenchu2::Edition::detect(&disc)?;
                crate::tenchu2::menu::remember(&path)?;
                match edition {
                    tenchu_assets::tenchu2::Edition::Europe => "tenchu2-europe-path",
                    tenchu_assets::tenchu2::Edition::Japan => "tenchu2-japan-path",
                }
            } else {
                crate::startup::open(&path)?;
                "disc-path"
            };
            Ok((path, preference))
        };
        let (path, preference) = match check() {
            Ok(result) => result,
            Err(error) => {
                if crate::source::archive::is_archive(&input) {
                    crate::disc_storage::discard_previous(&input);
                }
                return env
                    .throw_new(
                        jni_str!("java/io/IOException"),
                        jni::strings::JNIString::from(error),
                    )
                    .map(|()| jni::objects::JObjectArray::<jni::objects::JString>::null());
            }
        };
        let array = jni::objects::JObjectArray::<jni::objects::JString>::new(
            env,
            3,
            jni::objects::JString::null(),
        )?;
        let path = env.new_string(path.to_string_lossy())?;
        let preference = env.new_string(preference)?;
        array.set_element(env, 0, &path)?;
        array.set_element(env, 1, &preference)?;
        if let Some(message) = resource_only {
            let reason = env.new_string(message)?;
            array.set_element(env, 2, &reason)?;
        }
        Ok(array)
    })
    .resolve::<jni::errors::ThrowRuntimeExAndDefault>()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_org_tenchu_nativeport_LauncherActivity_prepareArtwork<'local>(
    mut env: jni::EnvUnowned<'local>,
    _class: jni::objects::JClass<'local>,
    root: jni::objects::JString<'local>,
    path: jni::objects::JString<'local>,
) -> jni::objects::JString<'local> {
    env.with_env(|env| -> jni::errors::Result<_> {
        let _ = DATA.set(PathBuf::from(root.to_string()));
        match crate::visuals::pack::unpack(Path::new(&path.to_string())) {
            Ok(_) => Ok(jni::objects::JString::null()),
            Err(error) => env.new_string(error),
        }
    })
    .resolve::<jni::errors::ThrowRuntimeExAndDefault>()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_org_tenchu_nativeport_LauncherActivity_startupGames<'local>(
    mut env: jni::EnvUnowned<'local>,
    _class: jni::objects::JClass<'local>,
    root: jni::objects::JString<'local>,
) -> jni::objects::JObjectArray<'local, jni::objects::JString<'local>> {
    env.with_env(|env| -> jni::errors::Result<_> {
        let root = DATA.get_or_init(|| PathBuf::from(root.to_string()));
        let games = crate::startup::android_games(root);
        let array = jni::objects::JObjectArray::<jni::objects::JString>::new(
            env,
            games.len(),
            jni::objects::JString::null(),
        )?;
        for (index, game) in games.into_iter().enumerate() {
            let name = env.new_string(game.android_key())?;
            array.set_element(env, index, &name)?;
        }
        Ok(array)
    })
    .resolve::<jni::errors::ThrowRuntimeExAndDefault>()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_org_tenchu_nativeport_LauncherActivity_crashReport<'local>(
    mut env: jni::EnvUnowned<'local>,
    _class: jni::objects::JClass<'local>,
    root: jni::objects::JString<'local>,
    latest: jni::sys::jboolean,
) -> jni::objects::JString<'local> {
    env.with_env(|env| -> jni::errors::Result<_> {
        let _ = DATA.set(PathBuf::from(root.to_string()));
        let Ok(root) = crate::storage::UserFile::CrashReports.path() else {
            return Ok(jni::objects::JString::null());
        };
        let path = crate::diagnostics::crash::recover(&root).or_else(|| {
            if !latest {
                return None;
            }
            std::fs::read_dir(&root)
                .ok()?
                .flatten()
                .filter(|e| {
                    let name = e.file_name();
                    let name = name.to_string_lossy();
                    name.starts_with("tenchu-crash-")
                        && name.ends_with(".json.gz")
                        && e.file_type().is_ok_and(|t| t.is_file())
                })
                .map(|e| e.path())
                .max()
        });
        match path {
            Some(path) => env.new_string(path.to_string_lossy().as_ref()),
            None => Ok(jni::objects::JString::null()),
        }
    })
    .resolve::<jni::errors::ThrowRuntimeExAndDefault>()
}

struct TextEditor {
    active: bool,
    focus: Option<egui::Id>,
    result: Option<Option<String>>,
}

static TEXT_EDITOR: std::sync::Mutex<TextEditor> = std::sync::Mutex::new(TextEditor {
    active: false,
    focus: None,
    result: None,
});

pub fn text_input(ctx: &egui::Context, mut input: egui::RawInput) -> (egui::RawInput, bool) {
    let mut editor = TEXT_EDITOR.lock().unwrap();
    let Some(text) = editor.result.take() else {
        return (input, false);
    };
    editor.active = false;
    if let Some(id) = editor.focus.take() {
        ctx.memory_mut(|m| m.request_focus(id));
    }
    input.focused = true;
    let events = &mut input.events;
    if let Some(text) = text {
        for pressed in [true, false] {
            events.push(egui::Event::Key {
                key: egui::Key::A,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: egui::Modifiers {
                    ctrl: true,
                    command: true,
                    ..Default::default()
                },
            });
        }
        // Backspace also permits replacing a field with an empty string.
        for pressed in [true, false] {
            events.push(egui::Event::Key {
                key: egui::Key::Backspace,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: Default::default(),
            });
        }
        events.push(egui::Event::Paste(text));
    }
    (input, true)
}

pub fn text_output(
    ctx: &egui::Context,
    mut frame: egui::FullOutput,
    edited: bool,
) -> egui::FullOutput {
    let output = &mut frame.platform_output;
    if edited {
        ctx.memory_mut(|m| {
            if let Some(id) = m.focused() {
                m.surrender_focus(id);
            }
        });
        output.ime = None;
    }
    let mut editor = TEXT_EDITOR.lock().unwrap();
    let text = if output.ime.take().is_some() && !editor.active {
        output
            .events
            .iter()
            .rev()
            .find_map(|e| e.widget_info().current_text_value.clone())
    } else {
        None
    };
    if text.is_some() {
        editor.active = true;
        editor.focus = ctx.memory(|m| m.focused());
    }
    drop(editor);
    if text.is_none() && output.commands.is_empty() {
        return frame;
    }
    let result = activity(|env, activity| {
        if let Some(value) = text {
            let value = env.new_string(value)?;
            env.call_method(
                activity,
                jni_str!("editText"),
                jni_sig!("(Ljava/lang/String;)V"),
                &[JValue::Object(&value)],
            )?;
        }
        for command in &output.commands {
            if let egui::OutputCommand::CopyText(text) = command {
                let text = env.new_string(text)?;
                env.call_method(
                    activity,
                    jni_str!("copyText"),
                    jni_sig!("(Ljava/lang/String;)V"),
                    &[JValue::Object(&text)],
                )?;
            }
        }
        Ok(())
    });
    if let Err(error) = result {
        TEXT_EDITOR.lock().unwrap().active = false;
        eprintln!("Android text input: {error}");
    }
    frame
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_org_tenchu_nativeport_GameActivity_submitText<'local>(
    mut env: jni::EnvUnowned<'local>,
    _class: jni::objects::JClass<'local>,
    accepted: jni::sys::jboolean,
    text: jni::objects::JString<'local>,
) {
    env.with_env(|_| -> jni::errors::Result<()> {
        TEXT_EDITOR.lock().unwrap().result = Some(accepted.then(|| text.to_string()));
        Ok(())
    })
    .resolve::<jni::errors::ThrowRuntimeExAndDefault>();
}

static BACK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn take_back() -> bool {
    BACK.swap(false, std::sync::atomic::Ordering::Relaxed)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_org_tenchu_nativeport_GameActivity_back(
    _env: jni::EnvUnowned<'_>,
    _class: jni::objects::JClass<'_>,
) {
    BACK.store(true, std::sync::atomic::Ordering::Relaxed);
}
