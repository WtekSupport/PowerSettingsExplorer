//! UI language: English or Russian (strict — no mixing).

use std::fs;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    Ru,
}

impl Lang {
    pub fn as_code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Ru => "ru",
        }
    }

    pub fn from_code(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "en" | "eng" | "english" => Some(Lang::En),
            "ru" | "rus" | "russian" | "рус" => Some(Lang::Ru),
            _ => None,
        }
    }

    pub fn combo_index(self) -> usize {
        match self {
            Lang::Ru => 0,
            Lang::En => 1,
        }
    }

    pub fn from_combo_index(i: isize) -> Option<Self> {
        match i {
            0 => Some(Lang::Ru),
            1 => Some(Lang::En),
            _ => None,
        }
    }
}

#[link(name = "kernel32")]
extern "system" {
    fn GetUserDefaultUILanguage() -> u16;
}

pub fn detect_system_lang() -> Lang {
    let langid = unsafe { GetUserDefaultUILanguage() };
    let primary = langid & 0x3FF;
    // LANG_RUSSIAN = 0x19
    if primary == 0x19 {
        Lang::Ru
    } else {
        Lang::En
    }
}

fn config_dir() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")?;
    let mut p = PathBuf::from(base);
    p.push("PowerSettingsExplorer");
    Some(p)
}

pub fn load_saved_lang() -> Option<Lang> {
    let mut path = config_dir()?;
    path.push("lang.txt");
    if let Ok(s) = fs::read_to_string(&path) {
        return Lang::from_code(&s);
    }
    // Migration from previous app folder name.
    let base = std::env::var_os("LOCALAPPDATA")?;
    let legacy = PathBuf::from(base)
        .join("PowerSettingsVisibility")
        .join("lang.txt");
    let s = fs::read_to_string(legacy).ok()?;
    Lang::from_code(&s)
}

pub fn save_lang(lang: Lang) {
    let Some(dir) = config_dir() else {
        return;
    };
    let _ = fs::create_dir_all(&dir);
    let path = dir.join("lang.txt");
    let _ = fs::write(path, lang.as_code());
}

pub fn initial_lang() -> Lang {
    load_saved_lang().unwrap_or_else(detect_system_lang)
}

pub struct UiText {
    pub window_title: &'static str,
    pub root_label: &'static str,
    pub loading: &'static str,
    pub pick_setting: &'static str,
    pub list_loaded: &'static str,
    pub vis_label: &'static str,
    pub vis_on: &'static str,
    pub vis_off: &'static str,
    pub vis_auto: &'static str,
    pub lang_label: &'static str,
    pub error_title: &'static str,
    pub registry_read_fail: &'static str,
    pub registry_write_fail: &'static str,
    pub richedit_fail: &'static str,
    pub elevate_fail: &'static str,
    pub elevate_caption: &'static str,
    pub section_purpose: &'static str,
    pub section_behavior: &'static str,
    pub section_practice: &'static str,
    pub section_in_group: &'static str,
    pub section_in_list: &'static str,
    pub section_where: &'static str,
    pub section_visibility: &'static str,
    pub no_catalog_body: &'static str,
    pub root_body: &'static str,
    pub group_fallback_hint: &'static str,
    pub group_body_fmt: &'static str, // {hint}, {count}
    pub unknown_item_body: &'static str,
    pub power_setting_fallback: &'static str,
    pub preset_label: &'static str,
    pub preset_apply: &'static str,
    pub preset_save: &'static str,
    pub preset_load: &'static str,
    pub preset_builtin_all_auto: &'static str,
    pub preset_builtin_catalog_on: &'static str,
    pub preset_builtin_essential: &'static str,
    pub preset_builtin_enthusiast: &'static str,
    pub preset_confirm: &'static str, // {count}
    pub preset_result: &'static str,   // {changed}, {errors}
    pub preset_save_title: &'static str,
    pub preset_load_title: &'static str,
    pub preset_filter: &'static str,
    pub preset_saved: &'static str,
    pub search_placeholder: &'static str,
    pub search_clear: &'static str,
    pub filter_all: &'static str,
    pub filter_on: &'static str,
    pub filter_off: &'static str,
    pub filter_auto: &'static str,
    pub filter_catalog: &'static str,
    pub expand_all: &'static str,
    pub collapse_all: &'static str,
    pub refresh_btn: &'static str,
    pub open_power_btn: &'static str,
    pub copy_guid_btn: &'static str,
    pub meta_group: &'static str,
    pub meta_guid: &'static str,
    pub meta_attrs: &'static str,
    pub meta_attrs_default: &'static str,
    pub meta_overview: &'static str, // {groups}, {settings}
    pub status_summary: &'static str, // {groups}, {settings}, {on}, {off}, {auto}
    pub status_filtered: &'static str, // {shown}, {total}
    pub status_changed: &'static str, // {name}, {mode}
    pub status_copied: &'static str, // {guid}
    pub status_refreshed: &'static str,
    pub no_matches: &'static str,
}

pub fn ui(lang: Lang) -> &'static UiText {
    match lang {
        Lang::Ru => &UI_RU,
        Lang::En => &UI_EN,
    }
}

static UI_RU: UiText = UiText {
    window_title: "Power Settings Explorer",
    root_label: "Параметры электропитания",
    loading: "Загрузка списка…",
    pick_setting: "Выберите параметр слева",
    list_loaded: "Список загружен из реестра Windows.\n\n\
Выберите пункт слева — справа появятся описание блоками и селектор видимости (Вкл / Выкл / Авто).",
    vis_label: "Показ в доп. параметрах:",
    vis_on: "Вкл",
    vis_off: "Выкл",
    vis_auto: "Авто",
    lang_label: "Язык:",
    error_title: "Ошибка",
    registry_read_fail: "Не удалось прочитать параметры из реестра (код {code}).\nЗапустите программу от имени администратора.",
    registry_write_fail: "Не удалось записать в реестр (код {code}).\nНужен запуск от администратора.",
    richedit_fail: "Не удалось загрузить riched20.dll (Rich Edit).",
    elevate_fail: "Для изменения видимости параметров нужны права администратора.\n\
Подтвердите запрос UAC или запустите программу «От имени администратора».",
    elevate_caption: "Power Settings Explorer",
    section_purpose: "Назначение",
    section_behavior: "Поведение",
    section_practice: "На практике",
    section_in_group: "В этом разделе",
    section_in_list: "В этом списке",
    section_where: "Где задать «От сети» / «От батареи»",
    section_visibility: "Видимость",
    no_catalog_body: "Что это за параметр\n\
У этого параметра пока нет подробного описания в каталоге программы.\n\n\
Как управлять видимостью\n\
Вы всё равно можете переключить его режим выше — «Вкл», «Выкл» или «Авто». \
Изменяется только показ пункта в окне дополнительных параметров Windows, а не его числовое значение.\n\n\
Совет\n\
Если нужно узнать, за что отвечает пункт, скопируйте его GUID кнопкой справа от названия и поищите по нему в документации.",
    root_body: "О программе\n\
Слева показаны реальные разделы и параметры из реестра Windows. Здесь можно быстро включить скрытые настройки или убрать лишние из окна «Дополнительные параметры электропитания».\n\n\
Как пользоваться\n\
Откройте любой раздел в дереве и выберите нужный параметр. Справа появится его описание, а над ним — переключатель видимости: «Вкл», «Выкл» или «Авто».\n\n\
Что означают режимы\n\
• Вкл — параметр всегда отображается в Windows.\n\
• Выкл — параметр скрыт, но сама настройка остаётся рабочей.\n\
• Авто — стандартное поведение Windows (удаляется значение Attributes).\n\n\
После изменений\n\
Нажмите «Электропитание» на верхней панели и заново откройте окно дополнительных параметров схемы — изменения появятся сразу.",
    group_fallback_hint: "Группа системных параметров электропитания Windows.",
    group_body_fmt: "О разделе\n\
{hint}\n\n\
Содержимое\n\
В этом разделе найдено параметров: {count}. Раскройте его в дереве слева и выберите любой пункт — справа появится подробное описание.\n\n\
Важно\n\
Переключатель видимости «Вкл / Выкл / Авто» работает только для отдельных параметров внутри раздела, но не для всей группы сразу. Для массовых изменений используйте пресеты сверху.",
    unknown_item_body: "О пункте\n\
Этот элемент дерева нельзя настроить напрямую. Раскройте его или выберите конкретный параметр внутри раздела.",
    power_setting_fallback: "Параметр электропитания",
    preset_label: "Пресет:",
    preset_apply: "Применить",
    preset_save: "Сохранить…",
    preset_load: "Загрузить…",
    preset_builtin_all_auto: "Как Windows (Авто везде)",
    preset_builtin_catalog_on: "Документированные (вкл.)",
    preset_builtin_essential: "Базовые разделы",
    preset_builtin_enthusiast: "Энтузиаст",
    preset_confirm: "Будет пересчитана видимость для {count} параметров в дереве.\n\
Перед массовым изменением рекомендуется точка восстановления.\n\n\
Продолжить?",
    preset_result: "Готово.\nИзменено: {changed}.\nБез изменений: {skipped}.\nОшибок записи: {errors}.",
    preset_save_title: "Сохранить пресет",
    preset_load_title: "Загрузить пресет",
    preset_filter: "Пресеты (*.preset)",
    preset_saved: "Пресет сохранён.",
    search_placeholder: "Поиск параметров или GUID… (Ctrl+F)",
    search_clear: "✕",
    filter_all: "Все",
    filter_on: "Только Вкл",
    filter_off: "Только Выкл",
    filter_auto: "Только Авто",
    filter_catalog: "С описанием",
    expand_all: "Развернуть",
    collapse_all: "Свернуть",
    refresh_btn: "Обновить",
    open_power_btn: "Электропитание",
    copy_guid_btn: "Копировать GUID",
    meta_group: "Раздел",
    meta_guid: "GUID",
    meta_attrs: "Attributes",
    meta_attrs_default: "нет (по умолчанию)",
    meta_overview: "Разделов: {groups}  •  Параметров: {settings}",
    status_summary: "Разделов: {groups}  •  Параметров: {settings}  •  Вкл: {on}  •  Выкл: {off}  •  Авто: {auto}",
    status_filtered: "Найдено: {shown} из {total}",
    status_changed: "«{name}» → {mode}",
    status_copied: "GUID скопирован: {guid}",
    status_refreshed: "Список обновлён из реестра",
    no_matches: "Нет совпадений по текущему фильтру или запросу.\n\nПопробуйте изменить строку поиска или выбрать фильтр «Все».",
};

static UI_EN: UiText = UiText {
    window_title: "Power Settings Explorer",
    root_label: "Power options",
    loading: "Loading list…",
    pick_setting: "Select a setting on the left",
    list_loaded: "The list was loaded from the Windows registry.\n\n\
Select an item on the left — a sectioned description and the visibility selector (On / Off / Auto) appear on the right.",
    vis_label: "Show in advanced settings:",
    vis_on: "On",
    vis_off: "Off",
    vis_auto: "Auto",
    lang_label: "Language:",
    error_title: "Error",
    registry_read_fail: "Failed to read power settings from the registry (code {code}).\nRun the program as administrator.",
    registry_write_fail: "Failed to write to the registry (code {code}).\nAdministrator rights are required.",
    richedit_fail: "Failed to load riched20.dll (Rich Edit).",
    elevate_fail: "Administrator rights are required to change setting visibility.\n\
Approve the UAC prompt or run the program as administrator.",
    elevate_caption: "Power Settings Explorer",
    section_purpose: "Purpose",
    section_behavior: "Behavior",
    section_practice: "In practice",
    section_in_group: "In this section",
    section_in_list: "In this list",
    section_where: "Where to set On battery / Plugged in",
    section_visibility: "Visibility",
    no_catalog_body: "What this setting is\n\
We don't have a curated description for this GUID in the built-in catalog yet.\n\n\
Visibility\n\
You can still toggle it between On, Off, and Auto above. Only its visibility in Windows Advanced power settings changes — its actual AC/DC values are never touched.\n\n\
Tip\n\
Use \"Copy GUID\" above if you'd like to look up technical documentation for this setting.",
    root_body: "What this app does\n\
The tree on the left lists real power sections and settings straight from your Windows registry. You can reveal hidden tuning options or declutter the Advanced power settings dialog.\n\n\
How to use\n\
Expand any section on the left and click a setting. Its description appears here, and the On / Off / Auto buttons right above let you change visibility in a single click.\n\n\
Visibility modes\n\
• On — always show the setting in Windows.\n\
• Off — hide it from the dialog without changing its value.\n\
• Auto — restore Windows default behavior (removes Attributes).\n\n\
Seeing your changes\n\
Click \"Power Options\" in the top toolbar and reopen the advanced settings window to see the updated list immediately.",
    group_fallback_hint: "A group of system power settings in Windows.",
    group_body_fmt: "About this section\n\
{hint}\n\n\
What's inside\n\
There are {count} settings in this section. Expand it on the left and click any item to read what it does.\n\n\
Good to know\n\
The On / Off / Auto buttons apply to individual settings rather than whole sections. To update many settings at once, use Presets in the top toolbar.",
    unknown_item_body: "About this item\n\
This tree item isn't directly configurable. Expand it or pick an individual setting inside a section.",
    power_setting_fallback: "Power setting",
    preset_label: "Preset:",
    preset_apply: "Apply",
    preset_save: "Save as…",
    preset_load: "Load…",
    preset_builtin_all_auto: "Windows default (Auto all)",
    preset_builtin_catalog_on: "Documented (show catalog)",
    preset_builtin_essential: "Essentials",
    preset_builtin_enthusiast: "Enthusiast",
    preset_confirm: "Visibility will be updated for {count} settings in the tree.\n\
Consider a restore point before bulk changes.\n\n\
Continue?",
    preset_result: "Done.\nChanged: {changed}.\nUnchanged: {skipped}.\nWrite errors: {errors}.",
    preset_save_title: "Save preset",
    preset_load_title: "Load preset",
    preset_filter: "Presets (*.preset)",
    preset_saved: "Preset saved.",
    search_placeholder: "Search settings or GUID… (Ctrl+F)",
    search_clear: "✕",
    filter_all: "All",
    filter_on: "On only",
    filter_off: "Off only",
    filter_auto: "Auto only",
    filter_catalog: "Documented",
    expand_all: "Expand",
    collapse_all: "Collapse",
    refresh_btn: "Refresh",
    open_power_btn: "Power Options",
    copy_guid_btn: "Copy GUID",
    meta_group: "Section",
    meta_guid: "GUID",
    meta_attrs: "Attributes",
    meta_attrs_default: "none (default)",
    meta_overview: "Sections: {groups}  •  Settings: {settings}",
    status_summary: "Sections: {groups}  •  Settings: {settings}  •  On: {on}  •  Off: {off}  •  Auto: {auto}",
    status_filtered: "Showing: {shown} of {total}",
    status_changed: "\"{name}\" → {mode}",
    status_copied: "GUID copied: {guid}",
    status_refreshed: "Refreshed from registry",
    no_matches: "No settings match the current search or filter.\n\nTry clearing the search box or switching the filter to \"All\".",
};

pub fn is_section_header(lang: Lang, line: &str) -> bool {
    let t = line.trim();
    let u = ui(lang);
    t == u.section_purpose
        || t == u.section_behavior
        || t == u.section_practice
        || t == u.section_in_group
        || t == u.section_in_list
        || t.starts_with(u.section_where)
        || t.starts_with(u.section_visibility)
        || t.starts_with("Видимость")
        || t.starts_with("Visibility")
        || t.starts_with("Где задать")
        || t.starts_with("Where to set")
        || matches!(
            t,
            "О программе"
                | "Как пользоваться"
                | "Что означают режимы"
                | "После изменений"
                | "О разделе"
                | "Содержимое"
                | "Важно"
                | "О пункте"
                | "Что это за параметр"
                | "Как управлять видимостью"
                | "Совет"
                | "What this app does"
                | "How to use"
                | "Visibility modes"
                | "Seeing your changes"
                | "About this section"
                | "What's inside"
                | "Good to know"
                | "About this item"
                | "What this setting is"
                | "Tip"
        )
}
