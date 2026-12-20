//! UI language for the parts of the app drawn natively (tray menu and the
//! macOS app menu). The webview handles its own strings; it tells us the
//! chosen language through `set_locale`. Presentation only: device commands
//! and protocol values never change.

use std::sync::atomic::{AtomicU8, Ordering};
use tauri::{AppHandle, Manager};

/// Index into [`LOCALES`]; `0` is English.
#[derive(Default)]
pub struct LocaleState(pub AtomicU8);

const LOCALES: [&str; 8] = ["en", "es-ES", "fr", "it", "de", "nl", "zh-CN", "ru"];

/// English source → [es-ES, fr, it, de, nl, zh-CN, ru].
const TRAY: &[(&str, [&str; 7])] = &[
    ("Open DJI Mic Control", ["Abrir DJI Mic Control", "Ouvrir DJI Mic Control", "Apri DJI Mic Control", "DJI Mic Control öffnen", "DJI Mic Control openen", "打开 DJI Mic Control", "Открыть DJI Mic Control"]),
    ("Start at login (hidden)", ["Abrir al iniciar sesión (oculta)", "Lancer à l'ouverture de session (masqué)", "Avvia al login (nascosta)", "Bei Anmeldung starten (ausgeblendet)", "Starten bij inloggen (verborgen)", "登录时启动（隐藏窗口）", "Запускать при входе (свёрнуто)"]),
    ("Quit", ["Salir", "Quitter", "Esci", "Beenden", "Stoppen", "退出", "Выход"]),
    ("Buy Me a Coffee…", ["Invítame a un café…", "Offrez-moi un café…", "Offrimi un caffè…", "Spendier mir einen Kaffee…", "Trakteer me op een koffie…", "请我喝杯咖啡…", "Угостить кофе…"]),
    ("Mic LEDs: On  →  Off", ["LED: activados  →  desactivados", "LED : activées  →  désactivées", "LED: accesi  →  spenti", "Mikrofon-LEDs: Ein  →  Aus", "Microfoon-leds: aan  →  uit", "麦克风指示灯：开  →  关", "Индикаторы TX: вкл  →  выкл"]),
    ("Mic LEDs: Off  →  On", ["LED: desactivados  →  activados", "LED : désactivées  →  activées", "LED: spenti  →  accesi", "Mikrofon-LEDs: Aus  →  Ein", "Microfoon-leds: uit  →  aan", "麦克风指示灯：关  →  开", "Индикаторы TX: выкл  →  вкл"]),
    ("Toggle Mic LEDs", ["Activar/desactivar LED", "Activer/désactiver les LED", "Attiva/disattiva LED", "Mikrofon-LEDs umschalten", "Microfoon-leds schakelen", "切换麦克风指示灯", "Переключить индикаторы TX"]),
    ("Noise Cancel: Strong  →  Basic", ["Cancelación de ruido: fuerte  →  básica", "Réduction de bruit : forte  →  basique", "Cancellazione rumore: forte  →  base", "Rauschunterdrückung: Stark  →  Basis", "Ruisonderdrukking: sterk  →  basis", "降噪挡位：强力  →  基础", "Шумоподавление: сильное  →  базовое"]),
    ("Noise Cancel: Basic  →  Strong", ["Cancelación de ruido: básica  →  fuerte", "Réduction de bruit : basique  →  forte", "Cancellazione rumore: base  →  forte", "Rauschunterdrückung: Basis  →  Stark", "Ruisonderdrukking: basis  →  sterk", "降噪挡位：基础  →  强力", "Шумоподавление: базовое  →  сильное"]),
    ("Toggle NC Mode (Basic / Strong)", ["Cambiar modo de cancelación (básica / fuerte)", "Changer le mode de réduction (basique / forte)", "Cambia modalità (base / forte)", "RU-Modus umschalten (Basis / Stark)", "Ruisonderdrukkingsmodus wisselen (basis / sterk)", "切换降噪挡位（基础 / 强力）", "Режим шумоподавления (базовое / сильное)"]),
    ("Noise Cancelling: On  →  Off", ["Cancelación de ruido: activada  →  desactivada", "Réduction de bruit : activée  →  désactivée", "Cancellazione rumore: attiva  →  disattiva", "Rauschunterdrückung: Ein  →  Aus", "Ruisonderdrukking: aan  →  uit", "降噪：开  →  关", "Шумоподавление: вкл  →  выкл"]),
    ("Noise Cancelling: Off  →  On", ["Cancelación de ruido: desactivada  →  activada", "Réduction de bruit : désactivée  →  activée", "Cancellazione rumore: disattiva  →  attiva", "Rauschunterdrückung: Aus  →  Ein", "Ruisonderdrukking: uit  →  aan", "降噪：关  →  开", "Шумоподавление: выкл  →  вкл"]),
    ("Toggle Noise Cancelling", ["Activar/desactivar cancelación de ruido", "Activer/désactiver la réduction de bruit", "Attiva/disattiva cancellazione rumore", "Rauschunterdrückung umschalten", "Ruisonderdrukking schakelen", "开关降噪", "Переключить шумоподавление"]),
];

fn index(app: &AppHandle) -> usize {
    app.state::<LocaleState>().0.load(Ordering::Relaxed) as usize
}

/// Translate a tray-menu label into the current UI language.
pub fn tr(app: &AppHandle, english: &'static str) -> &'static str {
    let i = index(app);
    if i == 0 {
        return english;
    }
    TRAY.iter()
        .find(|(en, _)| *en == english)
        .map(|(_, t)| t[i - 1])
        .unwrap_or(english)
}

#[tauri::command]
pub fn set_locale(app: AppHandle, locale: String) -> Result<(), String> {
    let i = LOCALES
        .iter()
        .position(|l| *l == locale)
        .ok_or_else(|| format!("Unsupported UI locale: {locale}"))?;
    let handle = app.clone();
    app.run_on_main_thread(move || {
        handle.state::<LocaleState>().0.store(i as u8, Ordering::Relaxed);
        super::set_tray_menu(&handle, &super::menu_state(&handle));
        #[cfg(target_os = "macos")]
        if let Ok(menu) = macos_menu(&handle, i) {
            let _ = handle.set_menu(menu);
        }
    })
    .map_err(|e| e.to_string())
}

/// The default macOS app menu with its labels translated, plus "Buy Me a
/// Coffee…" under About. Roles, shortcuts, Services and About metadata are
/// preserved since only the text changes.
#[cfg(target_os = "macos")]
fn macos_menu(app: &AppHandle, i: usize) -> tauri::Result<tauri::menu::Menu<tauri::Wry>> {
    use tauri::menu::{Menu, MenuItem, MenuItemKind};

    /// English → [es-ES, fr, it, de, nl, zh-CN, ru].
    const LABELS: &[(&str, [&str; 7])] = &[
        ("File", ["Archivo", "Fichier", "Archivio", "Ablage", "Archief", "文件", "Файл"]),
        ("Edit", ["Edición", "Édition", "Modifica", "Bearbeiten", "Wijzig", "编辑", "Правка"]),
        ("View", ["Visualización", "Présentation", "Vista", "Darstellung", "Weergave", "显示", "Вид"]),
        ("Window", ["Ventana", "Fenêtre", "Finestra", "Fenster", "Venster", "窗口", "Окно"]),
        ("Help", ["Ayuda", "Aide", "Aiuto", "Hilfe", "Help", "帮助", "Справка"]),
        ("Services", ["Servicios", "Services", "Servizi", "Dienste", "Voorzieningen", "服务", "Службы"]),
        ("Undo", ["Deshacer", "Annuler", "Annulla", "Widerrufen", "Herstel", "撤销", "Отменить"]),
        ("Redo", ["Rehacer", "Rétablir", "Ripeti", "Wiederholen", "Opnieuw", "重做", "Повторить"]),
        ("Cut", ["Cortar", "Couper", "Taglia", "Ausschneiden", "Knip", "剪切", "Вырезать"]),
        ("Copy", ["Copiar", "Copier", "Copia", "Kopieren", "Kopieer", "拷贝", "Скопировать"]),
        ("Paste", ["Pegar", "Coller", "Incolla", "Einsetzen", "Plak", "粘贴", "Вставить"]),
        ("Select All", ["Seleccionar todo", "Tout sélectionner", "Seleziona tutto", "Alles auswählen", "Selecteer alles", "全选", "Выбрать всё"]),
        ("Minimize", ["Minimizar", "Réduire", "Riduci a icona", "Im Dock ablegen", "Minimaliseer", "最小化", "Свернуть"]),
        ("Zoom", ["Zoom", "Zoom", "Zoom", "Zoomen", "Zoom", "缩放", "Изменить масштаб"]),
        ("Maximize", ["Zoom", "Zoom", "Zoom", "Zoomen", "Zoom", "缩放", "Изменить масштаб"]),
        ("Close", ["Cerrar ventana", "Fermer la fenêtre", "Chiudi finestra", "Fenster schließen", "Sluit venster", "关闭窗口", "Закрыть окно"]),
        ("Close Window", ["Cerrar ventana", "Fermer la fenêtre", "Chiudi finestra", "Fenster schließen", "Sluit venster", "关闭窗口", "Закрыть окно"]),
        ("Enter Full Screen", ["Pantalla completa", "Plein écran", "Schermo intero", "Vollbild", "Schermvullende weergave", "进入全屏幕", "На весь экран"]),
        ("Toggle Fullscreen", ["Pantalla completa", "Plein écran", "Schermo intero", "Vollbild", "Schermvullende weergave", "进入全屏幕", "На весь экран"]),
        ("Hide Others", ["Ocultar otros", "Masquer les autres", "Nascondi altre", "Andere ausblenden", "Verberg andere", "隐藏其他", "Скрыть остальные"]),
        ("Show All", ["Mostrar todo", "Tout afficher", "Mostra tutte", "Alle einblenden", "Toon alles", "全部显示", "Показать все"]),
    ];
    /// "About/Hide/Quit {app}" patterns → [es-ES, fr, it, de, nl, zh-CN, ru].
    const NAMED: &[(&str, [&str; 7])] = &[
        ("About ", ["Acerca de {}", "À propos de {}", "Informazioni su {}", "Über {}", "Over {}", "关于 {}", "О программе {}"]),
        ("Hide ", ["Ocultar {}", "Masquer {}", "Nascondi {}", "{} ausblenden", "Verberg {}", "隐藏 {}", "Скрыть {}"]),
        ("Quit ", ["Salir de {}", "Quitter {}", "Esci da {}", "{} beenden", "Stop {}", "退出 {}", "Завершить {}"]),
    ];

    let label = |text: &str| -> String {
        if let Some((_, t)) = LABELS.iter().find(|(en, _)| *en == text) {
            return t[i - 1].to_string();
        }
        for (prefix, t) in NAMED {
            if let Some(name) = text.strip_prefix(prefix) {
                return t[i - 1].replace("{}", name);
            }
        }
        text.to_string()
    };
    fn translate(items: Vec<MenuItemKind<tauri::Wry>>, label: &dyn Fn(&str) -> String) -> tauri::Result<()> {
        for item in items {
            match item {
                MenuItemKind::Submenu(menu) => {
                    menu.set_text(label(&menu.text()?))?;
                    translate(menu.items()?, label)?;
                }
                MenuItemKind::Predefined(item) => item.set_text(label(&item.text()?))?,
                MenuItemKind::MenuItem(item) => item.set_text(label(&item.text()?))?,
                _ => {}
            }
        }
        Ok(())
    }

    let menu = Menu::default(app)?;
    if i != 0 {
        translate(menu.items()?, &label)?;
    }
    // The first submenu is the one named after the app; About is its first item.
    // Clicks land in the tray's menu handler, which receives every menu event.
    if let Some(MenuItemKind::Submenu(app_menu)) = menu.items()?.into_iter().next() {
        let support = MenuItem::with_id(app, "support", tr(app, "Buy Me a Coffee…"), true, None::<&str>)?;
        app_menu.insert(&support, 1)?;
    }
    Ok(menu)
}
