//! 81-language global UI localization engine for Spotirs.
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Clone, Copy, Debug)]
pub struct LangMeta {
    pub code: &'static str,
    pub native: &'static str,
    pub english: &'static str,
}

/// 81 supported interface languages covering countries & Spotify markets worldwide.
pub const LANGUAGES: &[LangMeta] = &[
    // 20 full core languages (indices 0..20)
    LangMeta { code: "en", native: "English", english: "English" },
    LangMeta { code: "tr", native: "Türkçe", english: "Turkish" },
    LangMeta { code: "de", native: "Deutsch", english: "German" },
    LangMeta { code: "fr", native: "Français", english: "French" },
    LangMeta { code: "es", native: "Español", english: "Spanish" },
    LangMeta { code: "it", native: "Italiano", english: "Italian" },
    LangMeta { code: "pt", native: "Português", english: "Portuguese" },
    LangMeta { code: "ru", native: "Русский", english: "Russian" },
    LangMeta { code: "uk", native: "Українська", english: "Ukrainian" },
    LangMeta { code: "pl", native: "Polski", english: "Polish" },
    LangMeta { code: "nl", native: "Nederlands", english: "Dutch" },
    LangMeta { code: "sv", native: "Svenska", english: "Swedish" },
    LangMeta { code: "ar", native: "العربية", english: "Arabic" },
    LangMeta { code: "ja", native: "日本語", english: "Japanese" },
    LangMeta { code: "ko", native: "한국어", english: "Korean" },
    LangMeta { code: "zh", native: "中文 (简体)", english: "Chinese Simplified" },
    LangMeta { code: "hi", native: "हिन्दी", english: "Hindi" },
    LangMeta { code: "id", native: "Bahasa Indonesia", english: "Indonesian" },
    LangMeta { code: "vi", native: "Tiếng Việt", english: "Vietnamese" },
    LangMeta { code: "el", native: "Ελληνικά", english: "Greek" },
    // 61 additional world languages (indices 20..81, backed by i18n_world.rs)
    LangMeta { code: "az", native: "Azərbaycan", english: "Azerbaijani" },
    LangMeta { code: "kk", native: "Қазақша", english: "Kazakh" },
    LangMeta { code: "uz", native: "Oʻzbekcha", english: "Uzbek" },
    LangMeta { code: "ky", native: "Кыргызча", english: "Kyrgyz" },
    LangMeta { code: "tk", native: "Türkmençe", english: "Turkmen" },
    LangMeta { code: "ka", native: "ქართული", english: "Georgian" },
    LangMeta { code: "hy", native: "Հայերեն", english: "Armenian" },
    LangMeta { code: "he", native: "עברית", english: "Hebrew" },
    LangMeta { code: "fa", native: "فارسی", english: "Persian" },
    LangMeta { code: "ur", native: "اردو", english: "Urdu" },
    LangMeta { code: "bn", native: "বাংলা", english: "Bengali" },
    LangMeta { code: "ta", native: "தமிழ்", english: "Tamil" },
    LangMeta { code: "te", native: "తెలుగు", english: "Telugu" },
    LangMeta { code: "mr", native: "मराठी", english: "Marathi" },
    LangMeta { code: "gu", native: "ગુજરાતી", english: "Gujarati" },
    LangMeta { code: "kn", native: "ಕನ್ನಡ", english: "Kannada" },
    LangMeta { code: "ml", native: "മലയാളം", english: "Malayalam" },
    LangMeta { code: "pa", native: "ਪੰਜਾਬੀ", english: "Punjabi" },
    LangMeta { code: "si", native: "සිංහල", english: "Sinhala" },
    LangMeta { code: "ne", native: "नेपाली", english: "Nepali" },
    LangMeta { code: "ps", native: "پښتو", english: "Pashto" },
    LangMeta { code: "zh-TW", native: "繁體中文", english: "Chinese Traditional" },
    LangMeta { code: "th", native: "ไทย", english: "Thai" },
    LangMeta { code: "ms", native: "Bahasa Melayu", english: "Malay" },
    LangMeta { code: "tl", native: "Filipino / Tagalog", english: "Filipino" },
    LangMeta { code: "my", native: "မြန်မာ", english: "Burmese" },
    LangMeta { code: "km", native: "ខ្មែរ", english: "Khmer" },
    LangMeta { code: "lo", native: "ລາວ", english: "Lao" },
    LangMeta { code: "mn", native: "Монгол", english: "Mongolian" },
    LangMeta { code: "no", native: "Norsk", english: "Norwegian" },
    LangMeta { code: "da", native: "Dansk", english: "Danish" },
    LangMeta { code: "fi", native: "Suomi", english: "Finnish" },
    LangMeta { code: "is", native: "Íslenska", english: "Icelandic" },
    LangMeta { code: "lt", native: "Lietuvių", english: "Lithuanian" },
    LangMeta { code: "lv", native: "Latviešu", english: "Latvian" },
    LangMeta { code: "et", native: "Eesti", english: "Estonian" },
    LangMeta { code: "cs", native: "Čeština", english: "Czech" },
    LangMeta { code: "sk", native: "Slovenčina", english: "Slovak" },
    LangMeta { code: "hu", native: "Magyar", english: "Hungarian" },
    LangMeta { code: "ro", native: "Română", english: "Romanian" },
    LangMeta { code: "bg", native: "Български", english: "Bulgarian" },
    LangMeta { code: "hr", native: "Hrvatski", english: "Croatian" },
    LangMeta { code: "sr", native: "Српски", english: "Serbian" },
    LangMeta { code: "bs", native: "Bosanski", english: "Bosnian" },
    LangMeta { code: "sl", native: "Slovenščina", english: "Slovenian" },
    LangMeta { code: "mk", native: "Македонски", english: "Macedonian" },
    LangMeta { code: "sq", native: "Shqip", english: "Albanian" },
    LangMeta { code: "be", native: "Беларуская", english: "Belarusian" },
    LangMeta { code: "mt", native: "Malti", english: "Maltese" },
    LangMeta { code: "ga", native: "Gaeilge", english: "Irish" },
    LangMeta { code: "cy", native: "Cymraeg", english: "Welsh" },
    LangMeta { code: "ca", native: "Català", english: "Catalan" },
    LangMeta { code: "eu", native: "Euskara", english: "Basque" },
    LangMeta { code: "gl", native: "Galego", english: "Galician" },
    LangMeta { code: "af", native: "Afrikaans", english: "Afrikaans" },
    LangMeta { code: "sw", native: "Kiswahili", english: "Swahili" },
    LangMeta { code: "am", native: "አማርኛ", english: "Amharic" },
    LangMeta { code: "ha", native: "Hausa", english: "Hausa" },
    LangMeta { code: "yo", native: "Yorùbá", english: "Yoruba" },
    LangMeta { code: "zu", native: "isiZulu", english: "Zulu" },
    LangMeta { code: "so", native: "Soomaali", english: "Somali" },
];

static LANG_INDEX: AtomicUsize = AtomicUsize::new(0);

#[cfg(windows)]
fn os_locale_tag() -> Option<String> {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetUserDefaultLocaleName(lpLocaleName: *mut u16, cchLocaleName: i32) -> i32;
    }
    let mut buf = [0u16; 85];
    let len = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32) };
    if len > 1 {
        let s = String::from_utf16_lossy(&buf[..(len as usize - 1)]);
        return Some(s);
    }
    None
}

#[cfg(not(windows))]
fn os_locale_tag() -> Option<String> {
    for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(val) = std::env::var(var) {
            if !val.is_empty() && val != "C" && val != "POSIX" {
                return Some(val);
            }
        }
    }
    None
}

/// Detects one of the 81 supported languages from an arbitrary BCP-47 / POSIX locale tag.
pub fn parse_locale_tag(tag: &str) -> Option<&'static str> {
    let cleaned = tag.split('.').next()?.trim().replace('_', "-");
    let lower = cleaned.to_ascii_lowercase();
    if lower.starts_with("zh-tw")
        || lower.starts_with("zh-hk")
        || lower.starts_with("zh-mo")
        || lower.starts_with("zh-hant")
    {
        return Some("zh-TW");
    }
    let primary = lower.split('-').next()?;
    let mapped = match primary {
        "nb" | "nn" => "no",
        "iw" => "he",
        "fil" => "tl",
        "in" => "id",
        "mo" => "ro",
        other => other,
    };
    LANGUAGES
        .iter()
        .find(|l| l.code.eq_ignore_ascii_case(mapped))
        .map(|l| l.code)
}

/// Detects one of the 81 supported languages from the OS locale (e.g. `tr-TR` -> `"tr"`).
pub fn detect_device_lang() -> Option<&'static str> {
    let tag = os_locale_tag()?;
    parse_locale_tag(&tag)
}

/// Maps virtually any ISO-3166 country/market code worldwide to a supported language.
pub fn lang_from_market(market: &str) -> Option<&'static str> {
    match market.trim().to_ascii_uppercase().as_str() {
        // Turkic & Caucasus
        "TR" => Some("tr"),
        "AZ" => Some("az"),
        "KZ" => Some("kk"),
        "UZ" => Some("uz"),
        "KG" => Some("ky"),
        "TM" => Some("tk"),
        "GE" => Some("ka"),
        "AM" => Some("hy"),
        // Western & Central Europe
        "DE" | "AT" | "CH" | "LI" => Some("de"),
        "FR" | "BE" | "MC" | "LU" | "SN" | "CI" | "CM" | "CD" | "CG" | "GA" | "BJ" | "BF"
        | "ML" | "NE" | "TG" | "GN" | "TD" | "CF" | "MG" | "HT" | "DJ" | "KM" | "NC" | "PF" => {
            Some("fr")
        }
        "ES" | "MX" | "AR" | "CO" | "CL" | "PE" | "UY" | "EC" | "VE" | "BO" | "PY" | "CR"
        | "PA" | "GT" | "HN" | "SV" | "NI" | "DO" | "CU" | "PR" | "GQ" => Some("es"),
        "AD" => Some("ca"),
        "IT" | "SM" | "VA" => Some("it"),
        "BR" | "PT" | "AO" | "MZ" | "CV" | "GW" | "ST" | "TL" => Some("pt"),
        "NL" | "SR" | "AW" | "CW" | "SX" => Some("nl"),
        "PL" => Some("pl"),
        "CZ" => Some("cs"),
        "SK" => Some("sk"),
        "HU" => Some("hu"),
        "RO" | "MD" => Some("ro"),
        // Northern Europe & Baltics
        "SE" => Some("sv"),
        "NO" | "SJ" => Some("no"),
        "DK" | "FO" | "GL" => Some("da"),
        "FI" | "AX" => Some("fi"),
        "IS" => Some("is"),
        "LT" => Some("lt"),
        "LV" => Some("lv"),
        "EE" => Some("et"),
        // Eastern & Southeastern Europe
        "RU" => Some("ru"),
        "UA" => Some("uk"),
        "BY" => Some("be"),
        "BG" => Some("bg"),
        "HR" => Some("hr"),
        "RS" | "ME" => Some("sr"),
        "BA" => Some("bs"),
        "SI" => Some("sl"),
        "MK" => Some("mk"),
        "AL" | "XK" => Some("sq"),
        "GR" | "CY" => Some("el"),
        "MT" => Some("mt"),
        // Middle East & North Africa
        "SA" | "AE" | "EG" | "QA" | "KW" | "BH" | "OM" | "JO" | "LB" | "MA" | "DZ" | "TN"
        | "IQ" | "SY" | "YE" | "LY" | "SD" | "PS" | "MR" => Some("ar"),
        "IL" => Some("he"),
        "IR" | "TJ" => Some("fa"),
        "AF" => Some("ps"),
        // South Asia
        "IN" => Some("hi"),
        "PK" => Some("ur"),
        "BD" => Some("bn"),
        "LK" => Some("si"),
        "NP" => Some("ne"),
        // East & Southeast Asia
        "JP" => Some("ja"),
        "KR" | "KP" => Some("ko"),
        "CN" => Some("zh"),
        "TW" | "HK" | "MO" => Some("zh-TW"),
        "TH" => Some("th"),
        "ID" => Some("id"),
        "MY" | "BN" => Some("ms"),
        "VN" => Some("vi"),
        "PH" => Some("tl"),
        "MM" => Some("my"),
        "KH" => Some("km"),
        "LA" => Some("lo"),
        "MN" => Some("mn"),
        // Africa
        "ZA" | "NA" => Some("af"),
        "KE" | "TZ" | "UG" | "RW" | "BI" => Some("sw"),
        "ET" | "ER" => Some("am"),
        "NG" => Some("ha"),
        "SO" => Some("so"),
        // English-speaking worldwide
        "US" | "GB" | "CA" | "AU" | "NZ" | "IE" | "SG" | "JM" | "TT" | "BB" | "BS" | "BZ"
        | "GY" | "GH" | "ZW" | "ZM" | "BW" | "MW" | "SL" | "LR" | "GM" | "MU" | "SC" | "FJ"
        | "PG" | "SB" | "VU" | "WS" | "TO" | "AG" | "DM" | "GD" | "KN" | "LC" | "VC" | "BM"
        | "KY" | "GI" | "MV" | "BT" => Some("en"),
        _ => None,
    }
}

/// Resolves `"auto"` (or explicit code) using device OS language + Spotify account market,
/// updates both UI translation state and `spotirs_core::client` `Accept-Language`.
pub fn resolve_and_apply(pref: &str, spotify_market: &str) -> &'static str {
    let pref = pref.trim();
    let code = if pref.is_empty() || pref.eq_ignore_ascii_case("auto") {
        detect_device_lang()
            .or_else(|| lang_from_market(spotify_market))
            .unwrap_or("en")
    } else {
        LANGUAGES[index_of(pref)].code
    };
    set_lang(code);
    spotirs_core::client::set_accept_language(code);
    code
}

pub fn index_of(code: &str) -> usize {
    LANGUAGES
        .iter()
        .position(|l| l.code.eq_ignore_ascii_case(code))
        .unwrap_or(0)
}

pub fn set_lang(code: &str) {
    LANG_INDEX.store(index_of(code), Ordering::Relaxed);
}

pub fn current_index() -> usize {
    LANG_INDEX.load(Ordering::Relaxed).min(LANGUAGES.len() - 1)
}

pub fn current() -> LangMeta {
    LANGUAGES[current_index()]
}

/// Locale-aware uppercase (preserves Turkish dotted `i` -> `İ`).
pub fn to_upper(s: &str) -> String {
    if current().code == "tr" {
        let mut out = String::with_capacity(s.len());
        for c in s.chars() {
            if c == 'i' {
                out.push('İ');
            } else {
                out.extend(c.to_uppercase());
            }
        }
        out
    } else {
        s.to_uppercase()
    }
}

/// Translates an arbitrary runtime string slice using the 20-language table.
pub fn tr_str(key: &str) -> String {
    let idx = current_index();
    if idx == 0 {
        return key.to_string();
    }
    if let Some(hit) = lookup(key, idx) {
        return hit.to_string();
    }
    // Preserve ALL-CAPS headers (e.g. "PLAYLIST", "PROFILE", "SAVED").
    if key.chars().any(|c| c.is_ascii_alphabetic())
        && key.chars().all(|c| !c.is_ascii_lowercase())
    {
        let mut chars = key.chars();
        if let Some(first) = chars.next() {
            let title_case = format!("{}{}", first, chars.as_str().to_lowercase());
            if let Some(hit) = lookup(&title_case, idx) {
                return to_upper(hit);
            }
        }
    }
    key.to_string()
}

pub fn fmt_duration_long(ms: u64) -> String {
    let total_min = ms / 60000;
    let h = total_min / 60;
    let m = total_min % 60;
    if h > 0 {
        format!("{h} {} {m} {}", tr("hr"), tr("min"))
    } else {
        format!("{m} {}", tr("min"))
    }
}

pub fn tr(key: &'static str) -> &'static str {
    let idx = current_index();
    if idx == 0 {
        return key;
    }
    lookup(key, idx).unwrap_or(key)
}

/// Order of array elements matches `LANGUAGES[0..20]`:
/// 0:en, 1:tr, 2:de, 3:fr, 4:es, 5:it, 6:pt, 7:ru, 8:uk, 9:pl,
/// 10:nl, 11:sv, 12:ar, 13:ja, 14:ko, 15:zh, 16:hi, 17:id, 18:vi, 19:el
/// Indices 20..81 delegate to `crate::i18n_world::lookup_world`.
fn lookup(key: &str, idx: usize) -> Option<&'static str> {
    if idx >= 20 {
        return crate::i18n_world::lookup_world(key, LANGUAGES[idx].code);
    }
    let table: &[&str; 20] = match key {
        // Navigation & Chrome
        "Home" => &[
            "Home", "Ana Sayfa", "Startseite", "Accueil", "Inicio", "Home", "Início",
            "Главная", "Головна", "Start", "Home", "Hem", "الرئيسية", "ホーム", "홈",
            "主页", "होम", "Beranda", "Trang chủ", "Αρχική",
        ],
        "Search" => &[
            "Search", "Ara", "Suchen", "Rechercher", "Buscar", "Cerca", "Buscar",
            "Поиск", "Пошук", "Szukaj", "Zoeken", "Sök", "بحث", "検索", "검색",
            "搜索", "खोजें", "Cari", "Tìm kiếm", "Αναζήτηση",
        ],
        "Podcasts" => &[
            "Podcasts", "Podcastler", "Podcasts", "Podcasts", "Pódcasts", "Podcast", "Podcasts",
            "Подкасты", "Подкасти", "Podcasty", "Podcasts", "Poddar", "بودكاست", "ポッドキャスト",
            "팟캐스트", "播客", "पॉडकास्ट", "Podcast", "Podcast", "Podcast",
        ],
        "Your Library" => &[
            "Your Library", "Kitaplığın", "Bibliothek", "Bibliothèque", "Tu biblioteca",
            "La tua libreria", "Sua Biblioteca", "Моя медиатека", "Моя бібліотека",
            "Biblioteka", "Bibliotheek", "Ditt bibliotek", "مكتبتك", "マイライブラリ",
            "내 라이브러리", "音乐库", "आपकी लाइब्रेरी", "Koleksi Kamu", "Thư viện", "Η βιβλιοθήκη σου",
        ],
        "Library" => &[
            "Library", "Kitaplık", "Bibliothek", "Bibliothèque", "Biblioteca", "Libreria",
            "Biblioteca", "Медиатека", "Бібліотека", "Biblioteka", "Bibliotheek", "Bibliotek",
            "المكتبة", "ライブラリ", "라이브러리", "资料库", "लाइब्रेरी", "Koleksi", "Thư viện", "Βιβλιοθήκη",
        ],
        "Liked Songs" => &[
            "Liked Songs", "Beğenilen Şarkılar", "Lieblingssongs", "Titres likés",
            "Canciones que te gustan", "Brani che ti piacciono", "Músicas Curtidas",
            "Любимые треки", "Улюблені треки", "Polubione utwory", "Nummers die je leuk vindt",
            "Gillade låtar", "الأغاني المعجب بها", "お気に入りの曲", "좋아요 표시한 곡",
            "已点赞的歌曲", "पसंदीदा गाने", "Lagu yang Disukai", "Bài hát đã thích", "Αγαπημένα τραγούδια",
        ],
        "Recents" => &[
            "Recents", "Son Çalınanlar", "Zuletzt gehört", "Récents", "Recientes", "Recenti",
            "Recentes", "Недавние", "Недавні", "Ostatnie", "Recent", "Senaste", "الأخيرة",
            "最近の再生", "최근 재생", "最近播放", "हाल ही में", "Baru Diputar", "Gần đây", "Πρόσφατα",
        ],
        "Local Files" => &[
            "Local Files", "Yerel Dosyalar", "Lokale Dateien", "Fichiers locaux",
            "Archivos locales", "File locali", "Arquivos Locais", "Локальные файлы",
            "Локальні файли", "Pliki lokalne", "Lokale bestanden", "Lokala filer",
            "الملفات المحلية", "ローカルファイル", "로컬 파일", "本地文件", "स्थानीय फ़ाइलें",
            "File Lokal", "Tệp cục bộ", "Τοπικά αρχεία",
        ],
        "Settings" => &[
            "Settings", "Ayarlar", "Einstellungen", "Paramètres", "Ajustes", "Impostazioni",
            "Configurações", "Настройки", "Налаштування", "Ustawienia", "Instellingen",
            "Inställningar", "الإعدادات", "設定", "설정", "设置", "सेटिंग्स", "Pengaturan",
            "Cài đặt", "Ρυθμίσεις",
        ],
        "Back" => &[
            "Back", "Geri", "Zurück", "Retour", "Atrás", "Indietro", "Voltar", "Назад",
            "Назад", "Wstecz", "Terug", "Tillbaka", "رجوع", "戻る", "뒤로", "返回", "पीछे",
            "Kembali", "Quay lại", "Πίσω",
        ],
        "Forward" => &[
            "Forward", "İleri", "Vorwärts", "Suivant", "Adelante", "Avanti", "Avançar",
            "Вперёд", "Вперед", "Dalej", "Vooruit", "Framåt", "تقدم", "進む", "앞으로",
            "前进", "आगे", "Maju", "Tiến tới", "Μπροστά",
        ],
        "Collapse sidebar" => &[
            "Collapse sidebar", "Kenar çubuğunu daralt", "Seitenleiste einklappen",
            "Réduire la barre latérale", "Contraer barra lateral", "Comprimi barra laterale",
            "Recolher barra lateral", "Свернуть панель", "Згорнути панель", "Zwiń pasek boczny",
            "Zijbalk inklappen", "Fäll ihop sidopanel", "طي الشريط الجانبي", "サイドバーを折りたたむ",
            "사이드바 접기", "收起侧边栏", "साइडबार संक्षिप्त करें", "Ciutkan bilah sisi",
            "Thu gọn thanh bên", "Σύμπτυξη πλευρικής μπάρας",
        ],
        "Expand sidebar" => &[
            "Expand sidebar", "Kenar çubuğunu genişlet", "Seitenleiste erweitern",
            "Développer la barre latérale", "Expandir barra lateral", "Espandi barra laterale",
            "Expandir barra lateral", "Развернуть панель", "Розгорнути панель", "Rozwiń pasek boczny",
            "Zijbalk uitklappen", "Expandera sidopanel", "توسيع الشريط الجانبي", "サイドバーを展開",
            "사이드바 펼치기", "展开侧边栏", "साइडबार विस्तृत करें", "Luaskan bilah sisi",
            "Mở rộng thanh bên", "Ανάπτυξη πλευρικής μπάρας",
        ],
        "Profile and settings" => &[
            "Profile and settings", "Profil ve ayarlar", "Profil und Einstellungen",
            "Profil et paramètres", "Perfil y ajustes", "Profilo e impostazioni",
            "Perfil e configurações", "Профиль и настройки", "Профіль та налаштування",
            "Profil i ustawienia", "Profiel en instellingen", "Profil och inställningar",
            "الملف الشخصي والإعدادات", "プロフィールと設定", "프로필 및 설정", "个人资料与设置",
            "प्रोफ़ाइल और सेटिंग्स", "Profil dan pengaturan", "Hồ sơ và cài đặt", "Προφίλ και ρυθμίσεις",
        ],
        "Search or paste a link" => &[
            "Search or paste a link", "Ara veya bağlantı yapıştır", "Suchen oder Link einfügen",
            "Rechercher ou coller un lien", "Buscar o pegar un enlace", "Cerca o incolla un link",
            "Pesquisar ou colar link", "Поиск или ссылка", "Пошук або посилання",
            "Szukaj lub wklej link", "Zoek of plak een link", "Sök eller klistra in länk",
            "ابحث أو الصق رابطاً", "検索またはリンクを貼り付け", "검색 또는 링크 붙여넣기",
            "搜索或粘贴链接", "खोजें या लिंक पेस्ट करें", "Cari atau tempel tautan",
            "Tìm kiếm hoặc dán liên kết", "Αναζήτηση ή επικόλληση συνδέσμου",
        ],
        "Search songs, artists, podcasts or paste a link" => &[
            "Search songs, artists, podcasts or paste a link",
            "Şarkı, sanatçı, podcast ara veya bağlantı yapıştır",
            "Songs, Künstler, Podcasts suchen oder Link einfügen",
            "Rechercher titres, artistes, podcasts ou coller un lien",
            "Busca canciones, artistas, pódcasts o pega un enlace",
            "Cerca brani, artisti, podcast o incolla un link",
            "Busque músicas, artistas, podcasts ou cole um link",
            "Ищите треки, артистов, подкасты или вставьте ссылку",
            "Шукайте треки, виконавців, подкасти або вставте посилання",
            "Szukaj utworów, wykonawców, podcastów lub wklej link",
            "Zoek nummers, artiesten, podcasts of plak een link",
            "Sök låtar, artister, poddar eller klistra in länk",
            "ابحث عن الأغاني أو الفنانين أو البودكاست أو الصق رابطاً",
            "曲、アーティスト、ポッドキャストを検索またはリンク貼付",
            "곡, 아티스트, 팟캐스트 검색 또는 링크 붙여넣기",
            "搜索歌曲、艺人、播客或粘贴链接",
            "गाने, कलाकार, पॉडकास्ट खोजें या लिंक पेस्ट करें",
            "Cari lagu, artis, podcast, atau tempel tautan",
            "Tìm bài hát, nghệ sĩ, podcast hoặc dán liên kết",
            "Αναζήτηση τραγουδιών, καλλιτεχνών, podcast ή επικόλληση συνδέσμου",
        ],
        "Minimize window" => &[
            "Minimize window", "Pencereyi küçült", "Minimieren", "Réduire", "Minimizar",
            "Riduci a icona", "Minimizar", "Свернуть", "Згорнути", "Minimalizuj",
            "Minimaliseren", "Minimera", "تصغير", "最小化", "최소화", "最小化",
            "न्यूनतम करें", "Perkecil", "Thu nhỏ", "Ελαχιστοποίηση",
        ],
        "Maximize window" => &[
            "Maximize window", "Pencereyi büyüt", "Maximieren", "Agrandir", "Maximizar",
            "Ingrandisci", "Maximizar", "Развернуть", "Розгорнути", "Maksymalizuj",
            "Maximaliseren", "Maximera", "تكبير", "最大化", "최대화", "最大化",
            "अधिकतम करें", "Perbesar", "Phóng to", "Μεγιστοποίηση",
        ],
        "Close window" => &[
            "Close window", "Pencereyi kapat", "Schließen", "Fermer", "Cerrar", "Chiudi",
            "Fechar", "Закрыть", "Закрити", "Zamknij", "Sluiten", "Stäng", "إغلاق",
            "閉じる", "닫기", "关闭", "बंद करें", "Tutup", "Đóng", "Κλείσιμο",
        ],

        // Search & Filters
        "All" => &[
            "All", "Tümü", "Alle", "Tout", "Todo", "Tutti", "Todos", "Все", "Усе",
            "Wszystko", "Alles", "Alla", "الكل", "すべて", "전체", "全部", "सभी",
            "Semua", "Tất cả", "Όλα",
        ],
        "Music" => &[
            "Music", "Müzik", "Musik", "Musique", "Música", "Musica", "Música",
            "Музыка", "Музика", "Muzyka", "Muziek", "Musik", "موسيقى", "音楽", "음악",
            "音乐", "संगीत", "Musik", "Âm nhạc", "Μουσική",
        ],
        "Tracks" => &[
            "Tracks", "Şarkılar", "Titel", "Titres", "Canciones", "Brani", "Faixas",
            "Треки", "Треки", "Utwory", "Nummers", "Låtar", "المقاطع", "曲", "곡",
            "单曲", "ट्रैक", "Lagu", "Bài hát", "Κομμάτια",
        ],
        "Songs" => &[
            "Songs", "Şarkılar", "Songs", "Titres", "Canciones", "Brani", "Músicas",
            "Треки", "Пісні", "Utwory", "Nummers", "Låtar", "الأغاني", "曲", "곡",
            "歌曲", "गाने", "Lagu", "Bài hát", "Τραγούδια",
        ],
        "All songs" => &[
            "All songs", "Tüm şarkılar", "Alle Songs", "Tous les titres", "Todas las canciones",
            "Tutti i brani", "Todas as músicas", "Все треки", "Усі пісні", "Wszystkie utwory",
            "Alle nummers", "Alla låtar", "جميع الأغاني", "すべての曲", "모든 곡", "所有歌曲",
            "सभी गाने", "Semua lagu", "Tất cả bài hát", "Όλα τα τραγούδια",
        ],
        "Albums" => &[
            "Albums", "Albümler", "Alben", "Albums", "Álbumes", "Album", "Álbuns",
            "Альбомы", "Альбоми", "Albumy", "Albums", "Album", "الألبومات", "アルバム",
            "앨범", "专辑", "एल्बम", "Album", "Album", "Άλμπουμ",
        ],
        "Playlists" => &[
            "Playlists", "Çalma Listeleri", "Playlists", "Playlists", "Playlists", "Playlist",
            "Playlists", "Плейлисты", "Плейлисти", "Playlisty", "Afspeellijsten", "Spellistor",
            "قوائم التشغيل", "プレイリスト", "플레이리스트", "歌单", "प्लेलिस्ट", "Playlist",
            "Danh sách phát", "Λίστες",
        ],
        "Profiles" => &[
            "Profiles", "Profiller", "Profile", "Profils", "Perfiles", "Profili", "Perfis",
            "Профили", "Профілі", "Profile", "Profielen", "Profiler", "الملفات", "プロフィール",
            "프로필", "个人资料", "प्रोफ़ाइल", "Profil", "Hồ sơ", "Προφίλ",
        ],
        "Artists" => &[
            "Artists", "Sanatçılar", "Künstler", "Artistes", "Artistas", "Artisti", "Artistas",
            "Исполнители", "Виконавці", "Wykonawcy", "Artiesten", "Artister", "الفنانون",
            "アーティスト", "아티스트", "艺人", "कलाकार", "Artis", "Nghệ sĩ", "Καλλιτέχνες",
        ],
        "Podcasts & Shows" => &[
            "Podcasts & Shows", "Podcast ve Programlar", "Podcasts & Shows", "Podcasts et émissions",
            "Pódcasts y programas", "Podcast e show", "Podcasts e programas", "Подкасты и шоу",
            "Подкасти та шоу", "Podcasty i programy", "Podcasts & shows", "Poddar och program",
            "البودكاست والبرامج", "ポッドキャスト＆番組", "팟캐스트 및 프로그램", "播客与节目",
            "पॉडकास्ट और शो", "Podcast & Acara", "Podcast & Chương trình", "Podcast και εκπομπές",
        ],
        "Episodes" => &[
            "Episodes", "Bölümler", "Folgen", "Épisodes", "Episodios", "Episodi", "Episódios",
            "Выпуски", "Епізоди", "Odcinki", "Afleveringen", "Avsnitt", "الحلقات",
            "エピソード", "에피소드", "单集", "एपिसोड", "Episode", "Tập", "Επεισόδια",
        ],
        "Audiobooks" => &[
            "Audiobooks", "Sesli Kitaplar", "Hörbücher", "Livres audio", "Audiolibros",
            "Audiolibri", "Audiolivros", "Аудиокниги", "Аудіокниги", "Audiobooki",
            "Luisterboeken", "Ljudböcker", "الكتب الصوتية", "オーディオブック", "오디오북",
            "有声书", "ऑडियोबुक", "Buku Audio", "Sách nói", "Ηχητικά βιβλία",
        ],
        "Books" => &[
            "Books", "Kitaplar", "Bücher", "Livres", "Libros", "Libri", "Livros", "Книги",
            "Книги", "Książki", "Boeken", "Böcker", "الكتب", "ブック", "도서", "书籍",
            "किताबें", "Buku", "Sách", "Βιβλία",
        ],
        "Authors" => &[
            "Authors", "Yazarlar", "Autoren", "Auteurs", "Autores", "Autori", "Autores",
            "Авторы", "Автори", "Autorzy", "Auteurs", "Författare", "المؤلفون", "著者",
            "저자", "作者", "लेखक", "Penulis", "Tác giả", "Συγγραφείς",
        ],
        "Folders" => &[
            "Folders", "Klasörler", "Ordner", "Dossiers", "Carpetas", "Cartelle", "Pastas",
            "Папки", "Папки", "Foldery", "Mappen", "Mappar", "المجلدات", "フォルダ", "폴더",
            "文件夹", "फ़ोल्डर", "Folder", "Thư mục", "Φάκελοι",
        ],
        "Browse all" => &[
            "Browse all", "Hepsine göz at", "Alles durchsuchen", "Tout parcourir", "Explorar todo",
            "Sfoglia tutto", "Navegar por tudo", "Все категории", "Переглянути все",
            "Przeglądaj wszystko", "Alles bekijken", "Bläddra bland allt", "تصفح الكل",
            "すべて見る", "모두 둘러보기", "浏览全部", "सभी ब्राउज़ करें", "Jelajahi semua",
            "Duyệt tất cả", "Περιήγηση σε όλα",
        ],
        "Top result" => &[
            "Top result", "En iyi sonuç", "Top-Ergebnis", "Meilleur résultat", "Resultado principal",
            "Risultato principale", "Melhor resultado", "Лучший результат", "Найкращий результат",
            "Najlepszy wynik", "Beste resultaat", "Bästa resultat", "أفضل نتيجة", "上位の結果",
            "상위 검색 결과", "最佳结果", "शीर्ष परिणाम", "Hasil teratas", "Kết quả hàng đầu",
            "Κορυφαίο αποτέλεσμα",
        ],
        "Create" => &[
            "Create", "Oluştur", "Erstellen", "Créer", "Crear", "Crea", "Criar", "Создать",
            "Створити", "Utwórz", "Maken", "Skapa", "إنشاء", "作成", "만들기", "创建",
            "बनाएं", "Buat", "Tạo", "Δημιουργία",
        ],

        // Podcasts Hub Page
        "Podcasts Hub" => &[
            "Podcasts Hub", "Podcast Merkezi", "Podcast-Zentrale", "Espace Podcasts",
            "Centro de Pódcasts", "Hub Podcast", "Central de Podcasts", "Центр подкастов",
            "Центр подкастів", "Centrum podcastów", "Podcast-hub", "Poddcenral",
            "مركز البودكاست", "ポッドキャストハブ", "팟캐스트 허브", "播客中心",
            "पॉडकास्ट हब", "Pusat Podcast", "Trung tâm Podcast", "Κέντρο Podcast",
        ],
        "Following" => &[
            "Following", "Takip Edilenler", "Gefolgt", "Abonnements", "Siguiendo", "Seguiti",
            "Seguindo", "Подписки", "Підписки", "Obserwowane", "Volgend", "Följer",
            "المتابَعون", "フォロー中", "팔로잉", "已关注", "फ़ॉलोइंग", "Mengikuti",
            "Đang theo dõi", "Ακολουθείς",
        ],
        "Discover" => &[
            "Discover", "Keşfet", "Entdecken", "Découvrir", "Descubrir", "Scopri", "Descobrir",
            "Обзор", "Відкрити", "Odkrywaj", "Ontdekken", "Upptäck", "اكتشف", "見つける",
            "둘러보기", "发现", "खोजें", "Jelajahi", "Khám phá", "Ανακάλυψη",
        ],
        "Your Podcasts" => &[
            "Your Podcasts", "Takip Ettiğin Podcastler", "Deine Podcasts", "Vos podcasts",
            "Tus pódcasts", "I tuoi podcast", "Seus podcasts", "Ваши подкасты", "Ваші подкасти",
            "Twoje podcasty", "Jouw podcasts", "Dina poddar", "البودكاست الخاصة بك",
            "あなたのポッドキャスト", "내 팟캐스트", "你的播客", "आपके पॉडकास्ट", "Podcast Kamu",
            "Podcast của bạn", "Τα podcast σου",
        ],
        "Categories" => &[
            "Categories", "Kategoriler", "Kategorien", "Catégories", "Categorías", "Categorie",
            "Categorias", "Категории", "Категорії", "Kategorie", "Categorieën", "Kategorier",
            "الفئات", "カテゴリー", "카테고리", "分类", "श्रेणियाँ", "Kategori", "Danh mục",
            "Κατηγορίες",
        ],
        "Popular Podcasts" => &[
            "Popular Podcasts", "Popüler Podcastler", "Beliebte Podcasts", "Podcasts populaires",
            "Pódcasts populares", "Podcast popolari", "Podcasts populares", "Популярные подкасты",
            "Популярні подкасти", "Popularne podcasty", "Populaire podcasts", "Populära poddar",
            "بودكاست شائعة", "人気のポッドキャスト", "인기 팟캐스트", "热门播客", "लोकप्रिय पॉडकास्ट",
            "Podcast Populer", "Podcast phổ biến", "Δημοφιλή podcast",
        ],
        "Latest Episodes" => &[
            "Latest Episodes", "Öne Çıkan Bölümler", "Neueste Folgen", "Derniers épisodes",
            "Últimos episodios", "Ultimi episodi", "Episódios recentes", "Новые выпуски",
            "Останні епізоди", "Najnowsze odcinki", "Nieuwste afleveringen", "Senaste avsnitten",
            "أحدث الحلقات", "最新エピソード", "최신 에피소드", "最新单集", "नवीनतम एपिसोड",
            "Episode Terbaru", "Tập mới nhất", "Τελευταία επεισόδια",
        ],
        "No followed podcasts yet" => &[
            "No followed podcasts yet", "Henüz takip edilen podcast yok",
            "Noch keine abonnierten Podcasts", "Aucun podcast suivi pour le moment",
            "Aún no sigues ningún pódcast", "Nessun podcast seguito",
            "Nenhum podcast seguido ainda", "Пока нет подписок на подкасты",
            "Поки немає підписок на подкасти", "Brak obserwowanych podcastów",
            "Nog geen gevolgde podcasts", "Inga följda poddar ännu",
            "لا توجد بودكاست متابعة بعد", "フォロー中のポッドキャストはありません",
            "팔로우한 팟캐스트가 없습니다", "尚未关注任何播客", "अभी कोई पॉडकास्ट फ़ॉलो नहीं किया",
            "Belum ada podcast yang diikuti", "Chưa theo dõi podcast nào",
            "Δεν ακολουθείς κάποιο podcast ακόμα",
        ],
        "Explore categories below or switch to Discover." => &[
            "Explore categories below or switch to Discover.",
            "Aşağıdaki kategorilere göz at veya Keşfet sekmesine geç.",
            "Entdecke Kategorien unten oder wechsle zu Entdecken.",
            "Explorez les catégories ci-dessous ou passez à Découvrir.",
            "Explora las categorías abajo o cambia a Descubrir.",
            "Esplora le categorie qui sotto o passa a Scopri.",
            "Explore categorias abaixo ou vá para Descobrir.",
            "Изучите категории ниже или откройте Обзор.",
            "Перегляньте категорії нижче або перейдіть у Відкрити.",
            "Przeglądaj kategorie poniżej lub przejdź do Odkrywaj.",
            "Verken categorieën hieronder of ga naar Ontdekken.",
            "Utforska kategorier nedan eller byt till Upptäck.",
            "استكشف الفئات أدناه أو انتقل إلى اكتشف.",
            "下のカテゴリーを見るか「見つける」タブへ移動してください。",
            "아래 카테고리를 탐색하거나 둘러보기 탭으로 전환하세요.",
            "浏览下方分类或切换到“发现”标签。",
            "नीचे श्रेणियाँ देखें या खोजें टैब पर जाएँ।",
            "Jelajahi kategori di bawah atau buka tab Jelajahi.",
            "Khám phá danh mục bên dưới hoặc chuyển sang Khám phá.",
            "Εξερεύνησε κατηγορίες παρακάτω ή άνοιξε την Ανακάλυψη.",
        ],

        // Settings & Customization
        "Language" => &[
            "Language", "Dil", "Sprache", "Langue", "Idioma", "Lingua", "Idioma",
            "Язык", "Мова", "Język", "Taal", "Språk", "اللغة", "言語", "언어",
            "语言", "भाषा", "Bahasa", "Ngôn ngữ", "Γλώσσα",
        ],
        "Interface language" => &[
            "Interface language", "Arayüz dili", "Oberflächensprache", "Langue de l'interface",
            "Idioma de la interfaz", "Lingua interfaccia", "Idioma da interface",
            "Язык интерфейса", "Мова інтерфейсу", "Język interfejsu", "Interfacetaal",
            "Gränssnittsspråk", "لغة الواجهة", "表示言語", "인터페이스 언어", "界面语言",
            "इंटरफ़ेस भाषा", "Bahasa antarmuka", "Ngôn ngữ giao diện", "Γλώσσα διεπαφής",
        ],
        "Customization & Appearance" => &[
            "Customization & Appearance", "Özelleştirme ve Görünüm", "Anpassung & Aussehen",
            "Personnalisation et apparence", "Personalización y apariencia", "Personalizzazione e aspetto",
            "Personalização e aparência", "Оформление и интерфейс", "Персоналізація та вигляд",
            "Personalizacja i wygląd", "Aanpassing & uiterlijk", "Anpassning och utseende",
            "التخصيص والمظهر", "カスタマイズと外観", "사용자 지정 및 모양", "自定义与外观",
            "कस्टमाइज़ेशन और रूप", "Kustomisasi & Tampilan", "Tùy chỉnh & Giao diện",
            "Προσαρμογή και εμφάνιση",
        ],
        "Window controls" => &[
            "Window controls", "Pencere düğmeleri", "Fenstersteuerung", "Boutons de fenêtre",
            "Controles de ventana", "Controlli finestra", "Controles da janela", "Кнопки окна",
            "Кнопки вікна", "Przyciski okna", "Vensterknoppen", "Fönsterknappar", "أزرار النافذة",
            "ウィンドウボタン", "창 버튼 스타일", "窗口按钮样式", "विंडो बटन", "Kontrol jendela",
            "Nút cửa sổ", "Κουμπιά παραθύρου",
        ],
        "Theme preset" => &[
            "Theme preset", "Arka plan teması", "Hintergrund-Design", "Thème d'arrière-plan",
            "Tema de fondo", "Tema sfondo", "Tema de fundo", "Тема фона", "Тема фону",
            "Motyw tła", "Achtergrondthema", "Bakgrundstema", "سمة الخلفية", "背景テーマ",
            "배경 테마", "背景主题", "बैकग्राउंड थीम", "Tema latar", "Chủ đề nền", "Θέμα φόντου",
        ],
        "Accent color" => &[
            "Accent color", "Vurgu rengi", "Akzentfarbe", "Couleur d'accentuation",
            "Color de acento", "Colore accento", "Cor de destaque", "Акцентный цвет",
            "Колір акценту", "Kolor akcentu", "Accentkleur", "Accentfärg", "لون التمييز",
            "アクセントカラー", "강조 색상", "强调色", "एक्सेंट रंग", "Warna aksen",
            "Màu nhấn", "Χρώμα έμφασης",
        ],
        "Custom accent" => &[
            "Custom accent", "Özel vurgu rengi", "Eigene Akzentfarbe", "Accent personnalisé",
            "Acento personalizado", "Accento personalizzato", "Destaque personalizado",
            "Свой акцент", "Власний акцент", "Własny akcent", "Aangepaste accentkleur",
            "Egen accentfärg", "لون مخصص", "カスタムアクセント", "사용자 지정 강조색",
            "自定义强调色", "कस्टम एक्सेंट", "Aksen kustom", "Màu nhấn tùy chỉnh",
            "Προσαρμοσμένη έμφαση",
        ],
        "Custom background" => &[
            "Custom background", "Özel arka plan renkleri", "Eigener Hintergrund",
            "Arrière-plan personnalisé", "Fondo personalizado", "Sfondo personalizzato",
            "Fundo personalizado", "Свои цвета фона", "Власні кольори фону", "Własne tło",
            "Aangepaste achtergrond", "Egen bakgrund", "خلفية مخصصة", "カスタム背景色",
            "사용자 지정 배경색", "自定义背景色", "कस्टम बैकग्राउंड", "Latar kustom",
            "Nền tùy chỉnh", "Προσαρμοσμένο φόντο",
        ],
        "Surface style" => &[
            "Surface style", "Görünüş tarzı", "Oberflächenstil", "Style de surface",
            "Estilo de superficie", "Stile superficie", "Estilo de superfície", "Стиль поверхностей",
            "Стиль поверхонь", "Styl powierzchni", "Oppervlaktestijl", "Ytstil", "نمط السطح",
            "サーフェススタイル", "표면 스타일", "界面材质风格", "सतह शैली", "Gaya permukaan",
            "Kiểu bề mặt", "Στυλ επιφάνειας",
        ],
        "Glass opacity" => &[
            "Glass opacity", "Cam opaklığı", "Glas-Deckkraft", "Opacité du verre",
            "Opacidad del cristal", "Opacità vetro", "Opacidade do vidro", "Плотность стекла",
            "Щільність скла", "Krycie szkła", "Glasdekking", "Glasopacitet", "شفافية الزجاج",
            "ガラスの不透明度", "유리 불투명도", "玻璃不透明度", "ग्लास अपारदर्शिता",
            "Opasitas kaca", "Độ mờ kính", "Αδιαφάνεια γυαλιού",
        ],
        "Blur intensity" => &[
            "Blur intensity", "Bulanıklık yoğunluğu", "Unschärfe", "Intensité du flou",
            "Intensidad de desenfoque", "Intensità sfocatura", "Intensidade do desfoque",
            "Сила размытия", "Сила розмиття", "Siła rozmycia", "Vervaging", "Oskärpa",
            "شدة التمويه", "ぼかし強度", "블러 강도", "模糊强度", "ब्लर तीव्रता",
            "Intensitas blur", "Độ nhòe nền", "Ένταση θολώματος",
        ],
        "Ambient glow" => &[
            "Ambient glow", "Ortam parıltısı", "Umgebungsleuchten", "Lueur ambiante",
            "Brillo ambiental", "Bagliore ambientale", "Brilho ambiente", "Фоновое свечение",
            "Фонове сяйво", "Poświata tła", "Omgevingsgloed", "Bakgrundsglöd", "توهج الخلفية",
            "アンビエントグロー", "배경 글로우", "环境光晕", "एम्बिएंट ग्लो", "Cahaya latar",
            "Ánh sáng nền", "Λάμψη φόντου",
        ],
        "Wallpaper darkness" => &[
            "Wallpaper darkness", "Kapak arka plan karartması", "Hintergrund-Abdunklung",
            "Assombrissement du fond", "Oscuridad del fondo", "Scurimento sfondo",
            "Escurecimento do fundo", "Затемнение обложки", "Затемнення обкладинки",
            "Przyciemnienie tła", "Achtergrond donkerte", "Bakgrundsmörker", "تعتيم الخلفية",
            "壁紙の暗さ", "배경 어둡기", "壁纸暗度", "वॉलपेपर अंधेरा", "Kegelapan wallpaper",
            "Độ tối hình nền", "Σκοτεινότητα φόντου",
        ],
        "Corner roundness" => &[
            "Corner roundness", "Köşe yuvarlaklığı", "Eckenrundung", "Arrondi des coins",
            "Redondeo de esquinas", "Arrotondamento angoli", "Arredondamento", "Скругление углов",
            "Заокруглення кутів", "Zaokrąglenie rogów", "Hoekafronding", "Hörnrundning",
            "استدارة الزوايا", "角の丸み", "모서리 둥글기", "圆角程度", "कोने की गोलाई",
            "Kelengkungan sudut", "Độ bo góc", "Στρογγύλεμα γωνιών",
        ],
        "Font size" => &[
            "Font size", "Yazı boyutu", "Schriftgröße", "Taille de police", "Tamaño de fuente",
            "Dimensione testo", "Tamanho da fonte", "Размер шрифта", "Розмір шрифту",
            "Rozmiar czcionki", "Tekstgrootte", "Textstorlek", "حجم الخط", "文字サイズ",
            "글꼴 크기", "字体大小", "फ़ॉन्ट आकार", "Ukuran font", "Cỡ chữ", "Μέγεθος γραμματοσειράς",
        ],
        "Sidebar position" => &[
            "Sidebar position", "Kenar çubuğu konumu", "Seitenleisten-Position",
            "Position de la barre latérale", "Posición barra lateral", "Posizione barra laterale",
            "Posição da barra lateral", "Положение панели", "Розташування панелі",
            "Położenie paska", "Zijbalkpositie", "Sidopanelens läge", "موضع الشريط الجانبي",
            "サイドバーの位置", "사이드바 위치", "侧边栏位置", "साइडबार स्थिति",
            "Posisi bilah sisi", "Vị trí thanh bên", "Θέση πλευρικής μπάρας",
        ],
        "Player bar style" => &[
            "Player bar style", "Oynatıcı çubuğu tarzı", "Player-Leistenstil", "Style du lecteur",
            "Estilo del reproductor", "Stile barra player", "Estilo do player", "Стиль плеера",
            "Стиль плеєра", "Styl odtwarzacza", "Spelerstijl", "Spelarstil", "نمط شريط المشغل",
            "プレーヤーバー", "플레이어 바 스타일", "播放栏样式", "प्लेयर बार शैली",
            "Gaya bilah pemutar", "Kiểu thanh phát", "Στυλ μπάρας αναπαραγωγής",
        ],
        "Show title in top bar" => &[
            "Show title in top bar", "Üst çubukta başlığı göster", "Titel in Kopfleiste zeigen",
            "Afficher le titre en haut", "Mostrar título arriba", "Mostra titolo in alto",
            "Mostrar título no topo", "Показывать название сверху", "Показувати назву зверху",
            "Pokaż tytuł na górze", "Toon titel bovenaan", "Visa titel överst",
            "إظهار العنوان في الشريط العلوي", "トップバーにタイトル表示", "상단 바에 제목 표시",
            "在顶栏显示标题", "शीर्ष बार में शीर्षक दिखाएँ", "Tampilkan judul di bilah atas",
            "Hiển thị tiêu đề trên cùng", "Εμφάνιση τίτλου επάνω",
        ],
        "Reset appearance" => &[
            "Reset appearance", "Görünümü sıfırla", "Aussehen zurücksetzen",
            "Réinitialiser l'apparence", "Restablecer apariencia", "Ripristina aspetto",
            "Redefinir aparência", "Сбросить оформление", "Скинути оформлення",
            "Resetuj wygląd", "Uiterlijk resetten", "Återställ utseende", "إعادة تعيين المظهر",
            "外観をリセット", "모양 초기화", "重置外观", "रूप रीसेट करें", "Reset tampilan",
            "Đặt lại giao diện", "Επαναφορά εμφάνισης",
        ],
        "Blurred artwork" => &[
            "Blurred artwork", "Bulanık kapak arka planı", "Unscharfes Cover", "Pochette floutée",
            "Portada difuminada", "Copertina sfocata", "Capa desfocada", "Размытая обложка",
            "Розмита обкладинка", "Rozmyta okładka", "Vervagende hoes", "Suddigt omslag",
            "خلفية غلاف مموهة", "ぼかしアートワーク", "흐린 앨범 배경", "模糊专辑背景",
            "धुंधला आर्टवर्क", "Sampul buram", "Ảnh bìa làm mờ", "Θολό εξώφυλλο",
        ],
        "Energy saver · 30 fps" => &[
            "Energy saver · 30 fps", "Güç tasarrufu · 30 fps", "Energiesparmodus · 30 fps",
            "Économie d'énergie · 30 fps", "Ahorro de energía · 30 fps", "Risparmio energetico · 30 fps",
            "Economia de energia · 30 fps", "Энергосбережение · 30 fps", "Енергозбереження · 30 fps",
            "Oszczędzanie energii · 30 fps", "Energiebesparing · 30 fps", "Energisparläge · 30 fps",
            "توفير الطاقة · 30 إطاراً", "省電力 · 30 fps", "절전 모드 · 30 fps", "节能模式 · 30 fps",
            "ऊर्जा बचत · 30 fps", "Hemat daya · 30 fps", "Tiết kiệm pin · 30 fps", "Εξοικονόμηση · 30 fps",
        ],
        "Reduce motion" => &[
            "Reduce motion", "Hareketi azalt", "Bewegung reduzieren", "Réduire les animations",
            "Reducir movimiento", "Riduci animazioni", "Reduzir movimento", "Уменьшить анимацию",
            "Зменшити анімацію", "Ogranicz ruch", "Beweging verminderen", "Minska rörelse",
            "تقليل الحركة", "視差効果を減らす", "동작 줄이기", "减弱动态效果", "एनीमेशन कम करें",
            "Kurangi gerakan", "Giảm chuyển động", "Μείωση κίνησης",
        ],
        "Compact sidebar" => &[
            "Compact sidebar", "Dar kenar çubuğu", "Kompakte Seitenleiste",
            "Barre latérale compacte", "Barra lateral compacta", "Barra laterale compatta",
            "Barra lateral compacta", "Компактная панель", "Компактна панель",
            "Kompaktowy pasek", "Compacte zijbalk", "Kompakt sidopanel", "شريط جانبي مضغوط",
            "コンパクトサイドバー", "컴팩트 사이드바", "紧凑侧边栏", "कॉम्पैक्ट साइडबार",
            "Bilah sisi ringkas", "Thanh bên gọn", "Συμπαγής πλευρική μπάρα",
        ],

        // Playback & Other Settings Headings
        "Playback" => &[
            "Playback", "Oynatma", "Wiedergabe", "Lecture", "Reproducción", "Riproduzione",
            "Reprodução", "Воспроизведение", "Відтворення", "Odtwarzanie", "Afspelen",
            "Uppspelning", "التشغيل", "再生", "재생", "播放", "प्लेबैक", "Pemutaran",
            "Phát nhạc", "Αναπαραγωγή",
        ],
        "Volume" => &[
            "Volume", "Ses düzeyi", "Lautstärke", "Volume", "Volumen", "Volume", "Volume",
            "Громкость", "Гучність", "Głośność", "Volume", "Volym", "مستوى الصوت", "音量",
            "볼륨", "音量", "वॉल्यूम", "Volume", "Âm lượng", "Ένταση",
        ],
        "Audio output" => &[
            "Audio output", "Ses çıkışı", "Audioausgabe", "Sortie audio", "Salida de audio",
            "Uscita audio", "Saída de áudio", "Вывод звука", "Вивід звуку", "Wyjście audio",
            "Audio-uitvoer", "Ljudutgång", "مخرج الصوت", "音声出力", "오디오 출력", "音频输出",
            "ऑडियो आउटपुट", "Output audio", "Đầu ra âm thanh", "Έξοδος ήχου",
        ],
        "Choose device" => &[
            "Choose device", "Cihaz seç", "Gerät wählen", "Choisir un appareil",
            "Elegir dispositivo", "Scegli dispositivo", "Escolher dispositivo", "Выбрать устройство",
            "Вибрати пристрій", "Wybierz urządzenie", "Kies apparaat", "Välj enhet", "اختر جهازاً",
            "デバイスを選択", "기기 선택", "选择设备", "डिवाइस चुनें", "Pilih perangkat",
            "Chọn thiết bị", "Επιλογή συσκευής",
        ],
        "Repeat" => &[
            "Repeat", "Tekrarla", "Wiederholen", "Répéter", "Repetir", "Ripeti", "Repetir",
            "Повтор", "Повтор", "Powtarzanie", "Herhalen", "Upprepa", "تكرار", "リピート",
            "반복", "循环", "दोहराएं", "Ulangi", "Lặp lại", "Επανάληψη",
        ],
        "Off" => &[
            "Off", "Kapalı", "Aus", "Désactivé", "No", "Off", "Desligado", "Выкл", "Вимк",
            "Wył.", "Uit", "Av", "إيقاف", "オフ", "꺼짐", "关", "बंद", "Mati", "Tắt", "Ανενεργό",
        ],
        "One" => &[
            "One", "Tek", "Eins", "Un", "Uno", "Uno", "Uma", "Один", "Один", "Jeden",
            "Eén", "En", "واحد", "1曲", "한 곡", "单曲", "एक", "Satu", "Một", "Ένα",
        ],
        "Shuffle" => &[
            "Shuffle", "Karıştır", "Zufallswiedergabe", "Aléatoire", "Aleatorio", "Casuale",
            "Aleatório", "Перемешать", "Перемішати", "Losowo", "Shuffle", "Blanda", "عشوائي",
            "シャッフル", "셔플", "随机播放", "शफ़ल", "Acak", "Trộn bài", "Τυχαία",
        ],
        "Auto-advance" => &[
            "Auto-advance", "Otomatik geçiş", "Automatisch weiter", "Lecture automatique",
            "Reproducción automática", "Avanzamento automatico", "Avanço automático",
            "Автопереход", "Автоперехід", "Autoodtwarzanie", "Automatisch door", "Autospela",
            "التشغيل التلقائي", "自動再生", "자동 재생", "自动续播", "ऑटो-प्ले", "Putar otomatis",
            "Tự động phát tiếp", "Αυτόματη συνέχεια",
        ],
        "Canvas in Now Playing" => &[
            "Canvas in Now Playing", "Şimdi Çalınan'da Canvas", "Canvas im Player",
            "Canvas dans Lecture en cours", "Canvas en Reproduciendo", "Canvas in In riproduzione",
            "Canvas em Tocando agora", "Canvas на экране плеера", "Canvas на екрані плеєра",
            "Canvas w odtwarzaczu", "Canvas in Nu speelt", "Canvas i Spelas nu",
            "Canvas في قيد التشغيل", "再生画面のCanvas", "재생 화면 Canvas", "正在播放中的 Canvas",
            "नाउ प्लेइंग में कैनवास", "Canvas di Sedang Diputar", "Canvas khi đang phát",
            "Canvas στην αναπαραγωγή",
        ],
        "Media keys" => &[
            "Media keys", "Medya tuşları", "Medientasten", "Touches multimédia", "Teclas multimedia",
            "Tasti multimediali", "Teclas de mídia", "Медиаклавиши", "Медіаклавіші",
            "Klawisze multimedialne", "Mediatoetsen", "Mediatangenter", "مفاتيح الوسائط",
            "メディアキー", "미디어 키", "媒体快捷键", "मीडिया कुंजियाँ", "Tombol media",
            "Phím đa phương tiện", "Πλήκτρα πολυμέσων",
        ],
        "Lyrics" => &[
            "Lyrics", "Şarkı Sözleri", "Songtexte", "Paroles", "Letras", "Testi", "Letras",
            "Текст песни", "Текст пісні", "Tekst utworu", "Songtekst", "Låttexter", "كلمات الأغنية",
            "歌詞", "가사", "歌词", "बोल", "Lirik", "Lời bài hát", "Στίχοι",
        ],
        "Text size" => &[
            "Text size", "Metin boyutu", "Textgröße", "Taille du texte", "Tamaño de texto",
            "Dimensione testo", "Tamanho do texto", "Размер текста", "Розмір тексту",
            "Rozmiar tekstu", "Tekstgrootte", "Textstorlek", "حجم النص", "テキストサイズ",
            "텍스트 크기", "文字大小", "टेक्स्ट आकार", "Ukuran teks", "Cỡ chữ", "Μέγεθος κειμένου",
        ],
        "Small" => &[
            "Small", "Küçük", "Klein", "Petit", "Pequeño", "Piccolo", "Pequeno", "Мелкий",
            "Малий", "Mały", "Klein", "Liten", "صغير", "小", "작게", "小", "छोटा",
            "Kecil", "Nhỏ", "Μικρό",
        ],
        "Normal" => &[
            "Normal", "Normal", "Normal", "Normal", "Normal", "Normale", "Normal", "Обычный",
            "Звичайний", "Normalny", "Normaal", "Normal", "عادي", "標準", "보통", "标准",
            "सामान्य", "Normal", "Bình thường", "Κανονικό",
        ],
        "Large" => &[
            "Large", "Büyük", "Groß", "Grand", "Grande", "Grande", "Grande", "Крупный",
            "Великий", "Duży", "Groot", "Stor", "كبير", "大", "크게", "大", "बड़ा",
            "Besar", "Lớn", "Μεγάλο",
        ],
        "Progressive highlight" => &[
            "Progressive highlight", "Akıcı söz vurgusu", "Fortschreitende Hervorhebung",
            "Surlignage progressif", "Resaltado progresivo", "Evidenziazione progressiva",
            "Destaque progressivo", "Плавная подсветка", "Плавне підсвічування",
            "Płynne podświetlanie", "Vloeiende markering", "Stegvis markering", "تمييز تدريجي",
            "スムーズハイライト", "부드러운 강조", "逐字高亮", "क्रमिक हाइलाइट", "Sorotan halus",
            "Đánh dấu mượt", "Προοδευτική επισήμανση",
        ],
        "Timing adjustment" => &[
            "Timing adjustment", "Zamanlama ayarı", "Timing-Anpassung", "Réglage du timing",
            "Ajuste de sincronización", "Regolazione sincronizzazione", "Ajuste de tempo",
            "Синхронизация", "Синхронізація", "Synchronizacja", "Timing aanpassen",
            "Tidsjustering", "ضبط التوقيت", "タイミング調整", "싱크 조절", "时间偏移",
            "टाइमिंग समायोजन", "Penyesuaian waktu", "Chỉnh đồng bộ", "Ρύθμιση χρονισμού",
        ],
        "Storage" => &[
            "Storage", "Depolama", "Speicher", "Stockage", "Almacenamiento", "Archiviazione",
            "Armazenamento", "Хранилище", "Сховище", "Pamięć", "Opslag", "Lagring", "التخزين",
            "ストレージ", "저장 공간", "存储", "स्टोरेज", "Penyimpanan", "Bộ nhớ", "Αποθήκευση",
        ],
        "Cache limit after restart" => &[
            "Cache limit after restart", "Yeniden başlatma sonrası önbellek limiti",
            "Cache-Limit nach Neustart", "Limite du cache après redémarrage",
            "Límite de caché al reiniciar", "Limite cache al riavvio", "Limite de cache ao reiniciar",
            "Лимит кэша после перезапуска", "Ліміт кешу після перезапуску",
            "Limit pamięci podręcznej", "Cachelimiet na herstart", "Cachegräns efter omstart",
            "حد التخزين المؤقت بعد إعادة التشغيل", "再起動後のキャッシュ上限", "재시작 후 캐시 한도",
            "重启后缓存上限", "रीस्टार्ट के बाद कैश सीमा", "Batas cache setelah mulai ulang",
            "Giới hạn bộ đệm sau khi khởi động lại", "Όριο cache μετά την επανεκκίνηση",
        ],
        "About Spotirs" => &[
            "About Spotirs", "Spotirs Hakkında", "Über Spotirs", "À propos de Spotirs", "Acerca de Spotirs",
            "Informazioni su Spotirs", "Sobre o Spotirs", "О Spotirs", "Про Spotirs", "O Spotirs",
            "Over Spotirs", "Om Spotirs", "حول Spotirs", "Spotirs について", "Spotirs 정보", "关于 Spotirs",
            "Spotirs के बारे में", "Tentang Spotirs", "Giới thiệu Spotirs", "Σχετικά με το Spotirs",
        ],
        "Sign out" => &[
            "Sign out", "Çıkış yap", "Abmelden", "Déconnexion", "Cerrar sesión", "Esci",
            "Sair", "Выйти", "Вийти", "Wyloguj", "Uitloggen", "Logga ut", "تسجيل الخروج",
            "サインアウト", "로그아웃", "退出登录", "साइन आउट", "Keluar", "Đăng xuất", "Αποσύνδεση",
        ],
        "Sign in with Spotify" => &[
            "Sign in with Spotify", "Spotify ile giriş yap", "Mit Spotify anmelden",
            "Se connecter avec Spotify", "Iniciar sesión con Spotify", "Accedi con Spotify",
            "Entrar com o Spotify", "Войти через Spotify", "Увійти через Spotify",
            "Zaloguj przez Spotify", "Inloggen met Spotify", "Logga in med Spotify",
            "تسجيل الدخول عبر Spotify", "Spotify でサインイン", "Spotify로 로그인",
            "使用 Spotify 登录", "Spotify से साइन इन करें", "Masuk dengan Spotify",
            "Đăng nhập bằng Spotify", "Σύνδεση με Spotify",
        ],
        "Welcome to Spotirs" => &[
            "Welcome to Spotirs", "Spotirs'a Hoş Geldin", "Willkommen bei Spotirs", "Bienvenue sur Spotirs",
            "Bienvenido a Spotirs", "Benvenuto su Spotirs", "Bem-vindo ao Spotirs",
            "Добро пожаловать в Spotirs", "Ласкаво просимо до Spotirs", "Witaj w Spotirs",
            "Welkom bij Spotirs", "Välkommen till Spotirs", "مرحباً بك في Spotirs", "Spotirs へようこそ",
            "Spotirs에 오신 것을 환영합니다", "欢迎使用 Spotirs", "Spotirs में आपका स्वागत है",
            "Selamat datang di Spotirs", "Chào mừng đến với Spotirs", "Καλώς ήρθες στο Spotirs",
        ],
        "Play" => &[
            "Play", "Oynat", "Abspielen", "Lire", "Reproducir", "Riproduci", "Tocar",
            "Воспроизвести", "Відтворити", "Odtwórz", "Afspelen", "Spela", "تشغيل",
            "再生", "재생", "播放", "चलाएं", "Putar", "Phát", "Αναπαραγωγή",
        ],
        "Pause" => &[
            "Pause", "Duraklat", "Pause", "Pause", "Pausa", "Pausa", "Pausar", "Пауза",
            "Пауза", "Pauza", "Pauze", "Pausa", "إيقاف مؤقت", "一時停止", "일시정지",
            "暂停", "रोकें", "Jeda", "Tạm dừng", "Παύση",
        ],
        "Add to queue" => &[
            "Add to queue", "Sıraya ekle", "Zur Warteschlange", "Ajouter à la file",
            "Añadir a la cola", "Aggiungi in coda", "Adicionar à fila", "В очередь",
            "У чергу", "Dodaj do kolejki", "Aan wachtrij toevoegen", "Lägg i kö",
            "أضف إلى القائمة", "キューに追加", "재생목록에 추가", "添加到播放队列",
            "कतार में जोड़ें", "Tambahkan ke antrean", "Thêm vào hàng chờ", "Προσθήκη στην ουρά",
        ],
        "Show Spotirs" => &[
            "Show Spotirs", "Spotirs'ı Göster", "Spotirs anzeigen", "Afficher Spotirs", "Mostrar Spotirs",
            "Mostra Spotirs", "Mostrar Spotirs", "Показать Spotirs", "Показати Spotirs", "Pokaż Spotirs",
            "Toon Spotirs", "Visa Spotirs", "إظهار Spotirs", "Spotirs を表示", "Spotirs 표시", "显示 Spotirs",
            "Spotirs दिखाएं", "Tampilkan Spotirs", "Hiện Spotirs", "Εμφάνιση Spotirs",
        ],
        "Quit Spotirs" => &[
            "Quit Spotirs", "Spotirs'dan Çık", "Spotirs beenden", "Quitter Spotirs", "Salir de Spotirs",
            "Esci da Spotirs", "Sair do Spotirs", "Выйти из Spotirs", "Вийти з Spotirs", "Zamknij Spotirs",
            "Spotirs afsluiten", "Avsluta Spotirs", "إنهاء Spotirs", "Spotirs を終了", "Spotirs 종료",
            "退出 Spotirs", "Spotirs बंद करें", "Keluar Spotirs", "Thoát Spotirs", "Έξοδος από Spotirs",
        ],
        "Left" => &[
            "Left", "Sol", "Links", "Gauche", "Izquierda", "Sinistra", "Esquerda",
            "Слева", "Ліворуч", "Lewo", "Links", "Vänster", "يسار", "左", "왼쪽",
            "左侧", "बाएं", "Kiri", "Trái", "Αριστερά",
        ],
        "Right" => &[
            "Right", "Sağ", "Rechts", "Droite", "Derecha", "Destra", "Direita",
            "Справа", "Праворуч", "Prawo", "Rechts", "Höger", "يمين", "右", "오른쪽",
            "右侧", "दाएं", "Kanan", "Phải", "Δεξιά",
        ],
        "Sharp" => &[
            "Sharp", "Keskin", "Scharf", "Net", "Recto", "Netto", "Reto", "Острые",
            "Гострі", "Ostre", "Scherp", "Skarp", "حاد", "シャープ", "각짐", "锐利",
            "तीखा", "Tajam", "Sắc nét", "Αιχμηρό",
        ],
        "Balanced" => &[
            "Balanced", "Dengeli", "Ausgewogen", "Équilibré", "Equilibrado", "Bilanciato",
            "Equilibrado", "Средние", "Збалансовані", "Zrównoważone", "Gebalanceerd",
            "Balanserad", "متوازن", "バランス", "균형", "均衡", "संतुलित", "Seimbang",
            "Cân bằng", "Ισορροπημένο",
        ],
        "Round" => &[
            "Round", "Yuvarlak", "Rund", "Arrondi", "Redondo", "Rotondo", "Arredondado",
            "Круглые", "Округлі", "Okrągłe", "Rond", "Rund", "دائري", "丸み", "둥글게",
            "圆润", "गोल", "Bulat", "Bo tròn", "Στρογγυλό",
        ],
        "Floating" => &[
            "Floating", "Yüzen", "Schwebend", "Flottant", "Flotante", "Fluttuante",
            "Flutuante", "Плавающий", "Плаваючий", "Pływający", "Zwevend", "Flytande",
            "عائم", "フローティング", "플로팅", "悬浮", "फ्लोटिंग", "Mengambang", "Nổi", "Αιωρούμενο",
        ],
        "Docked" => &[
            "Docked", "Sabit", "Angedockt", "Ancré", "Acoplado", "Ancorato", "Fixo",
            "Закреплён", "Закріплений", "Zadokowany", "Vastgezet", "Dockad", "مثبت",
            "固定", "고정형", "停靠", "डॉक्ड", "Menempel", "Gắn cố định", "Σταθερό",
        ],
        "Compact" => &[
            "Compact", "Kompakt", "Kompakt", "Compact", "Compacto", "Compatto", "Compacto",
            "Компактный", "Компактний", "Kompaktowy", "Compact", "Kompakt", "مضغوط",
            "コンパクト", "컴팩트", "紧凑", "कॉम्पैक्ट", "Ringkas", "Gọn", "Συμπαγές",
        ],
        "Liquid Glass" => &[
            "Liquid Glass", "Sıvı Cam", "Liquid Glass", "Verre liquide", "Cristal líquido",
            "Vetro liquido", "Vidro líquido", "Жидкое стекло", "Рідке скло", "Płynne szkło",
            "Vloeibaar glas", "Flytande glas", "زجاج سائل", "リキッドグラス", "리퀴드 글래스",
            "液态玻璃", "लिक्विड ग्लास", "Kaca Cair", "Kính lỏng", "Υγρό γυαλί",
        ],
        "Frosted" => &[
            "Frosted", "Buzlu Cam", "Mattiert", "Givré", "Esmerilado", "Satinato", "Fosco",
            "Матовый", "Матовий", "Matowe", "Matglas", "Frostat", "زجاج مصنفر", "すりガラス",
            "반투명", "磨砂", "फ्रॉस्टेड", "Buram", "Kính mờ", "Αμμοβολή",
        ],
        "Flat" => &[
            "Flat", "Düz", "Flach", "Plat", "Plano", "Piatto", "Plano", "Плоский",
            "Плаский", "Płaski", "Vlak", "Platt", "مسطح", "フラット", "플랫", "扁平",
            "फ़्लैट", "Datar", "Phẳng", "Επίπεδο",
        ],
        "High Contrast" => &[
            "High Contrast", "Yüksek Kontrast", "Hoher Kontrast", "Contraste élevé",
            "Alto contraste", "Alto contrasto", "Alto contraste", "Высокий контраст",
            "Високий контраст", "Wysoki kontrast", "Hoog contrast", "Hög kontrast",
            "تباين عالٍ", "ハイコントラスト", "고대비", "高对比度", "उच्च कंट्रास्ट",
            "Kontras Tinggi", "Tương phản cao", "Υψηλή αντίθεση",
        ],
        "Check for updates" => &[
            "Check for updates", "Güncellemeleri kontrol et", "Nach Updates suchen",
            "Vérifier les mises à jour", "Buscar actualizaciones", "Cerca aggiornamenti",
            "Verificar atualizações", "Проверить обновления", "Перевірити оновлення",
            "Sprawdź aktualizacje", "Controleren op updates", "Sök efter uppdateringar",
            "التحقق من التحديثات", "アップデートを確認", "업데이트 확인", "检查更新",
            "अपडेट जांचें", "Periksa pembaruan", "Kiểm tra cập nhật", "Έλεγχος ενημερώσεων",
        ],
        "Try again" => &[
            "Try again", "Tekrar dene", "Erneut versuchen", "Réessayer", "Reintentar",
            "Riprova", "Tentar novamente", "Повторить", "Спробувати знову", "Spróbuj ponownie",
            "Opnieuw proberen", "Försök igen", "حاول مجدداً", "再試行", "다시 시도", "重试",
            "पुनः प्रयास करें", "Coba lagi", "Thử lại", "Δοκίμασε ξανά",
        ],
        "Couldn’t open this page" => &[
            "Couldn’t open this page", "Bu sayfa açılamadı", "Seite konnte nicht geladen werden",
            "Impossible d'ouvrir cette page", "No se pudo abrir esta página",
            "Impossibile aprire questa pagina", "Não foi possível abrir esta página",
            "Не удалось открыть страницу", "Не вдалося відкрити сторінку",
            "Nie udało się otworzyć strony", "Kon deze pagina niet openen",
            "Kunde inte öppna sidan", "تعذر فتح هذه الصفحة", "ページを開けませんでした",
            "페이지를 열 수 없습니다", "无法打开此页面", "यह पृष्ठ नहीं खुल सका",
            "Tidak dapat membuka halaman ini", "Không thể mở trang này",
            "Δεν ήταν δυνατή η φόρτωση",
        ],
        "Nothing here yet" => &[
            "Nothing here yet", "Henüz burada bir şey yok", "Hier ist noch nichts",
            "Rien ici pour l'instant", "Nada aquí todavía", "Ancora nulla qui",
            "Nada por aqui ainda", "Здесь пока пусто", "Тут поки порожньо",
            "Nic tu jeszcze nie ma", "Hier is nog niets", "Inget här än",
            "لا يوجد شيء هنا بعد", "まだ何もありません", "아직 항목이 없습니다",
            "这里还没有内容", "यहाँ अभी कुछ नहीं है", "Belum ada apa pun di sini",
            "Chưa có gì ở đây", "Δεν υπάρχει τίποτα ακόμα",
        ],
        "Queue" => &[
            "Queue", "Sıra", "Warteschlange", "File d'attente", "Cola", "Coda", "Fila",
            "Очередь", "Черга", "Kolejka", "Wachtrij", "Kö", "قائمة الانتظار", "キュー",
            "재생목록", "播放队列", "कतार", "Antrean", "Hàng chờ", "Ουρά",
        ],
        "Clear search history" => &[
            "Clear search history", "Arama geçmişini temizle", "Suchverlauf löschen",
            "Effacer l'historique", "Borrar historial", "Cancella cronologia",
            "Limpar histórico", "Очистить историю поиска", "Очистити історію пошуку",
            "Wyczyść historię wyszukiwania", "Zoekgeschiedenis wissen", "Rensa sökhistorik",
            "مسح سجل البحث", "検索履歴を削除", "검색 기록 지우기", "清除搜索历史",
            "खोज इतिहास साफ़ करें", "Hapus riwayat pencarian", "Xóa lịch sử tìm kiếm",
            "Εκκαθάριση ιστορικού",
        ],
        "Downloads" => &[
            "Downloads", "İndirilenler", "Downloads", "Téléchargements", "Descargas",
            "Download", "Downloads", "Загрузки", "Завантаження", "Pobrane", "Downloads",
            "Nedladdningar", "التنزيلات", "ダウンロード", "다운로드", "已下载",
            "डाउनलोड", "Unduhan", "Đã tải xuống", "Λήψεις",
        ],
        "Download" => &[
            "Download", "İndir", "Herunterladen", "Télécharger", "Descargar", "Scarica",
            "Baixar", "Скачать", "Завантажити", "Pobierz", "Downloaden", "Ladda ner",
            "تنزيل", "ダウンロード", "다운로드", "下载", "डाउनलोड करें", "Unduh", "Tải xuống",
            "Λήψη",
        ],
        "Downloaded" => &[
            "Downloaded", "İndirildi", "Heruntergeladen", "Téléchargé", "Descargado",
            "Scaricato", "Baixado", "Скачано", "Завантажено", "Pobrano", "Gedownload",
            "Nedladdad", "تم التنزيل", "ダウンロード済み", "다운로드됨", "已下载",
            "डाउनलोड किया गया", "Terunduh", "Đã tải", "Λήφθηκε",
        ],
        "Remove download" => &[
            "Remove download", "İndirileni kaldır", "Download entfernen",
            "Supprimer le téléchargement", "Eliminar descarga", "Rimuovi download",
            "Remover download", "Удалить загрузку", "Видалити завантаження", "Usuń pobrany",
            "Download verwijderen", "Ta bort nedladdning", "إزالة التنزيل", "ダウンロードを削除",
            "다운로드 삭제", "删除下载", "डाउनलोड हटाएँ", "Hapus unduhan", "Xóa bản tải xuống",
            "Κατάργηση λήψης",
        ],
        "Copy link" => &[
            "Copy link", "Bağlantıyı kopyala", "Link kopieren", "Copier le lien",
            "Copiar enlace", "Copia link", "Copiar link", "Скопировать ссылку",
            "Копіювати посилання", "Kopiuj link", "Link kopiëren", "Kopiera länk",
            "نسخ الرابط", "リンクをコピー", "링크 복사", "复制链接", "लिंक कॉपी करें",
            "Salin tautan", "Sao chép liên kết", "Αντιγραφή συνδέσμου",
        ],
        "Playing from" => &[
            "Playing from", "Çalma listesi", "Wiedergabe aus", "Lecture depuis",
            "Reproduciendo desde", "In riproduzione da", "Tocando de", "Играет из",
            "Грає з", "Odtwarzane z", "Afspelen uit", "Spelar från", "التشغيل من",
            "再生元", "재생 위치", "正在播放自", "यहाँ से चल रहा है", "Diputar dari",
            "Đang phát từ", "Αναπαραγωγή από",
        ],
        "In playlists" => &[
            "In playlists", "Bulunduğu listeler", "In Playlists", "Dans les playlists",
            "En playlists", "Nelle playlist", "Nas playlists", "В плейлистах",
            "У плейлистах", "Na playlistach", "In afspeellijsten", "I spellistor",
            "في قوائم التشغيل", "収録プレイリスト", "포함된 플레이리스트", "所在歌单",
            "प्लेलिस्ट में", "Di playlist", "Trong danh sách phát", "Σε λίστες",
        ],
        "No downloads yet" => &[
            "No downloads yet", "Henüz indirilen müzik yok", "Noch keine Downloads",
            "Aucun téléchargement", "Sin descargas aún", "Nessun download",
            "Nenhum download ainda", "Загрузок пока нет", "Завантажень поки немає",
            "Brak pobranych", "Nog geen downloads", "Inga nedladdningar ännu",
            "لا توجد تنزيلات بعد", "ダウンロードはありません", "다운로드한 항목이 없습니다",
            "暂无下载内容", "अभी कोई डाउनलोड नहीं", "Belum ada unduhan",
            "Chưa có bản tải xuống nào", "Δεν υπάρχουν λήψεις ακόμα",
        ],
        "Download tracks or playlists to listen without internet." => &[
            "Download tracks or playlists to listen without internet.",
            "İnternet olmadan dinlemek için şarkı veya çalma listesi indir.",
            "Lade Songs oder Playlists für die Offline-Wiedergabe herunter.",
            "Téléchargez des titres ou playlists pour écouter hors ligne.",
            "Descarga canciones o playlists para escuchar sin conexión.",
            "Scarica brani o playlist per ascoltare offline.",
            "Baixe músicas ou playlists para ouvir sem internet.",
            "Скачайте треки или плейлисты, чтобы слушать без интернета.",
            "Завантажте треки або плейлисти для прослуховування офлайн.",
            "Pobierz utwory lub playlisty, aby słuchać offline.",
            "Download nummers of afspeellijsten om offline te luisteren.",
            "Ladda ner låtar eller spellistor för att lyssna offline.",
            "نزّل الأغاني أو قوائم التشغيل للاستماع بدون إنترنت.",
            "オフライン再生するには曲やプレイリストをダウンロードしてください。",
            "오프라인으로 들으려면 곡이나 플레이리스트를 다운로드하세요.",
            "下载歌曲或歌单即可离线收听。",
            "बिना इंटरनेट सुनने के लिए गाने या प्लेलिस्ट डाउनलोड करें।",
            "Unduh lagu atau playlist untuk didengarkan tanpa internet.",
            "Tải bài hát hoặc danh sách phát để nghe không cần mạng.",
            "Κατέβασε τραγούδια ή λίστες για ακρόαση εκτός σύνδεσης.",
        ],
        "Up Next" | "Up next" => &[
            "Up Next", "Sıradaki", "Als Nächstes", "À suivre", "A continuación",
            "Prossimo", "A seguir", "Далее", "Далі", "Następne", "Volgende", "Nästa",
            "التالي", "次に再生", "다음 곡", "接下来播放", "अगला", "Berikutnya",
            "Tiếp theo", "Επόμενο",
        ],

        // --- Full App Coverage: Search History, Profile, Library, Tables, Categories, Menus, EQ, Stage ---
        "Auto (Device / Spotify)" => &[
            "Auto (Device / Spotify)", "Otomatik (Cihaz / Spotify)", "Auto (Gerät / Spotify)",
            "Auto (Appareil / Spotify)", "Auto (Dispositivo / Spotify)", "Auto (Dispositivo / Spotify)",
            "Auto (Dispositivo / Spotify)", "Авто (Устройство / Spotify)", "Авто (Пристрій / Spotify)",
            "Auto (Urządzenie / Spotify)", "Auto (Apparaat / Spotify)", "Auto (Enhet / Spotify)",
            "تلقائي (الجهاز / Spotify)", "自動 (デバイス / Spotify)", "자동 (기기 / Spotify)",
            "自动 (设备 / Spotify)", "ऑटो (डिवाइस / Spotify)", "Otomatis (Perangkat / Spotify)",
            "Tự động (Thiết bị / Spotify)", "Αυτόματο (Συσκευή / Spotify)",
        ],
        "Search history" => &[
            "Search history", "Arama geçmişi", "Suchverlauf", "Historique de recherche",
            "Historial de búsqueda", "Cronologia ricerche", "Histórico de pesquisa",
            "История поиска", "Історія пошуку", "Historia wyszukiwania", "Zoekgeschiedenis",
            "Sökhistorik", "سجل البحث", "検索履歴", "검색 기록", "搜索历史", "खोज इतिहास",
            "Riwayat pencarian", "Lịch sử tìm kiếm", "Ιστορικό αναζήτησης",
        ],
        "No recent searches yet." => &[
            "No recent searches yet.", "Henüz yakın zamanda arama yok.", "Noch keine Suchanfragen.",
            "Aucune recherche récente.", "Aún no hay búsquedas recientes.", "Nessuna ricerca recente.",
            "Nenhuma pesquisa recente ainda.", "Недавних запросов пока нет.",
            "Нещодавніх пошуків ще немає.", "Brak ostatnich wyszukiwań.", "Nog geen recente zoekopdrachten.",
            "Inga senaste sökningar än.", "لا توجد عمليات بحث حديثة بعد.", "最近の検索はまだありません。",
            "최근 검색 기록이 없습니다.", "暂无最近搜索。", "अभी कोई हालिया खोज नहीं है।",
            "Belum ada pencarian terbaru.", "Chưa có tìm kiếm gần đây.", "Δεν υπάρχουν πρόσφατες αναζητήσεις.",
        ],
        "Profile" => &[
            "Profile", "Profil", "Profil", "Profil", "Perfil", "Profilo", "Perfil",
            "Профиль", "Профіль", "Profil", "Profiel", "Profil", "الملف الشخصي", "プロフィール",
            "프로필", "个人资料", "प्रोफ़ाइल", "Profil", "Hồ sơ", "Προφίλ",
        ],
        "Public playlists" => &[
            "Public playlists", "Herkese açık çalma listeleri", "Öffentliche Playlists",
            "Playlists publiques", "Playlists públicas", "Playlist pubbliche", "Playlists públicas",
            "Открытые плейлисты", "Публічні плейлисти", "Publiczne playlisty",
            "Openbare afspeellijsten", "Offentliga spellistor", "قوائم التشغيل العامة",
            "公開プレイリスト", "공개 플레이리스트", "公开歌单", "सार्वजनिक प्लेलिस्ट",
            "Playlist publik", "Danh sách phát công khai", "Δημόσιες λίστες",
        ],
        "public playlists" => &[
            "public playlists", "herkese açık çalma listesi", "öffentliche Playlists",
            "playlists publiques", "playlists públicas", "playlist pubbliche", "playlists públicas",
            "открытых плейлистов", "публічних плейлистів", "publicznych playlist",
            "openbare afspeellijsten", "offentliga spellistor", "قائمة تشغيل عامة",
            "公開プレイリスト", "공개 플레이리스트", "个公开歌单", "सार्वजनिक प्लेलिस्ट",
            "playlist publik", "danh sách công khai", "δημόσιες λίστες",
        ],
        "No public playlists to show." => &[
            "No public playlists to show.", "Gösterilecek herkese açık çalma listesi yok.",
            "Keine öffentlichen Playlists.", "Aucune playlist publique à afficher.",
            "No hay playlists públicas.", "Nessuna playlist pubblica.",
            "Nenhuma playlist pública.", "Нет открытых плейлистов.", "Немає публічних плейлистів.",
            "Brak publicznych playlist.", "Geen openbare afspeellijsten.", "Inga offentliga spellistor.",
            "لا توجد قوائم تشغيل عامة.", "公開プレイリストはありません。", "공개 플레이리스트가 없습니다.",
            "暂无公开歌单。", "दिखाने के लिए कोई सार्वजनिक प्लेलिस्ट नहीं।",
            "Tidak ada playlist publik.", "Không có danh sách phát công khai.",
            "Δεν υπάρχουν δημόσιες λίστες.",
        ],
        "Followers" => &[
            "Followers", "Takipçiler", "Follower", "Abonnés", "Seguidores", "Follower",
            "Seguidores", "Подписчики", "Підписники", "Obserwujący", "Volgers", "Följare",
            "المتابعون", "フォロワー", "팔로워", "粉丝", "फ़ॉलोअर्स", "Pengikut",
            "Người theo dõi", "Ακόλουθοι",
        ],
        "followers" => &[
            "followers", "takipçi", "Follower", "abonnés", "seguidores", "follower",
            "seguidores", "подписчиков", "підписників", "obserwujących", "volgers", "följare",
            "متابع", "フォロワー", "팔로워", "粉丝", "फ़ॉलोअर्स", "pengikut",
            "người theo dõi", "ακόλουθοι",
        ],
        "following" => &[
            "following", "takip edilen", "gefolgt", "abonnements", "siguiendo", "seguiti",
            "seguindo", "подписок", "підписок", "obserwowanych", "volgend", "följer",
            "متابَع", "フォロー中", "팔로잉", "关注", "फ़ॉलोइंग", "mengikuti",
            "đang theo dõi", "ακολουθεί",
        ],
        "Recently played" => &[
            "Recently played", "Son çalınanlar", "Zuletzt gehört", "Écoutés récemment",
            "Escuchados recientemente", "Ascoltati di recente", "Tocados recentemente",
            "Недавно прослушанные", "Нещодавно прослухані", "Ostatnio odtwarzane",
            "Onlangs afgespeeld", "Nyligen spelade", "تم تشغيلها مؤخراً", "最近再生した項目",
            "최근 재생한 항목", "最近播放", "हाल ही में चलाए गए", "Baru saja diputar",
            "Đã phát gần đây", "Πρόσφατες αναπαραγωγές",
        ],
        "Saved" => &[
            "Saved", "Kaydedilenler", "Gespeichert", "Enregistrés", "Guardados", "Salvati",
            "Salvos", "Сохранённые", "Збережені", "Zapisane", "Opgeslagen", "Sparade",
            "المحفوظة", "保存済み", "저장됨", "已保存", "सहेजे गए", "Tersimpan",
            "Đã lưu", "Αποθηκευμένα",
        ],
        "Save" => &[
            "Save", "Kaydet", "Speichern", "Enregistrer", "Guardar", "Salva", "Salvar",
            "Сохранить", "Зберегти", "Zapisz", "Opslaan", "Spara", "حفظ", "保存", "저장",
            "保存", "सहेजें", "Simpan", "Lưu", "Αποθήκευση",
        ],
        "Playlist" => &[
            "Playlist", "Çalma Listesi", "Playlist", "Playlist", "Playlist", "Playlist",
            "Playlist", "Плейлист", "Плейлист", "Playlista", "Afspeellijst", "Spellista",
            "قائمة تشغيل", "プレイリスト", "플레이리스트", "歌单", "प्लेलिस्ट", "Playlist",
            "Danh sách phát", "Λίστα",
        ],
        "Album" => &[
            "Album", "Albüm", "Album", "Album", "Álbum", "Album", "Álbum", "Альбом",
            "Альбом", "Album", "Album", "Album", "ألبوم", "アルバム", "앨범", "专辑",
            "एल्बम", "Album", "Album", "Άλμπουμ",
        ],
        "Artist" => &[
            "Artist", "Sanatçı", "Künstler", "Artiste", "Artista", "Artista", "Artista",
            "Исполнитель", "Виконавець", "Wykonawca", "Artiest", "Artist", "فنان",
            "アーティスト", "아티스트", "艺人", "कलाकार", "Artis", "Nghệ sĩ", "Καλλιτέχνης",
        ],
        "Podcast" => &[
            "Podcast", "Podcast", "Podcast", "Podcast", "Pódcast", "Podcast", "Podcast",
            "Подкаст", "Подкаст", "Podcast", "Podcast", "Podd", "بودكاست", "ポッドキャスト",
            "팟캐스트", "播客", "पॉडकास्ट", "Podcast", "Podcast", "Podcast",
        ],
        "Audiobook" => &[
            "Audiobook", "Sesli Kitap", "Hörbuch", "Livre audio", "Audiolibro", "Audiolibro",
            "Audiolivro", "Аудиокнига", "Аудіокнига", "Audiobook", "Luisterboek", "Ljudbok",
            "كتاب صوتي", "オーディオブック", "오디오북", "有声书", "ऑडियोबुक", "Buku Audio",
            "Sách nói", "Ηχητικό βιβλίο",
        ],
        "Folder" => &[
            "Folder", "Klasör", "Ordner", "Dossier", "Carpeta", "Cartella", "Pasta",
            "Папка", "Папка", "Folder", "Map", "Mapp", "مجلد", "フォルダ", "폴더",
            "文件夹", "फ़ोल्डर", "Folder", "Thư mục", "Φάκελος",
        ],
        "Collection" => &[
            "Collection", "Koleksiyon", "Sammlung", "Collection", "Colección", "Raccolta",
            "Coleção", "Коллекция", "Колекція", "Kolekcja", "Collectie", "Samling",
            "مجموعة", "コレクション", "컬렉션", "收藏", "संग्रह", "Koleksi", "Bộ sưu tập",
            "Συλλογή",
        ],
        "Episode" => &[
            "Episode", "Bölüm", "Folge", "Épisode", "Episodio", "Episodio", "Episódio",
            "Выпуск", "Епізод", "Odcinek", "Aflevering", "Avsnitt", "حلقة", "エピソード",
            "에피소드", "单集", "एपिसोड", "Episode", "Tập", "Επεισόδιο",
        ],
        "Other" => &[
            "Other", "Diğer", "Sonstiges", "Autre", "Otro", "Altro", "Outro", "Другое",
            "Інше", "Inne", "Overig", "Annat", "أخرى", "その他", "기타", "其他", "अन्य",
            "Lainnya", "Khác", "Άλλο",
        ],
        "You" => &[
            "You", "Sen", "Du", "Vous", "Tú", "Tu", "Você", "Вы", "Ви", "Ty", "Jij",
            "Du", "أنت", "あなた", "나", "你", "आप", "Kamu", "Bạn", "Εσύ",
        ],
        "Title" => &[
            "Title", "Başlık", "Titel", "Titre", "Título", "Titolo", "Título", "Название",
            "Назва", "Tytuł", "Titel", "Titel", "العنوان", "タイトル", "제목", "标题",
            "शीर्षक", "Judul", "Tiêu đề", "Τίτλος",
        ],
        "Plays" => &[
            "Plays", "Dinlenme", "Wiedergaben", "Écoutes", "Reproducciones", "Ascolti",
            "Reproduções", "Прослушивания", "Прослуховування", "Odtworzenia", "Aantal keer afgespeeld",
            "Spelningar", "التشغيلات", "再生回数", "재생 횟수", "播放次数", "प्ले",
            "Diputar", "Lượt phát", "Αναπαραγωγές",
        ],
        "songs" => &[
            "songs", "şarkı", "Songs", "titres", "canciones", "brani", "músicas", "треков",
            "пісень", "utworów", "nummers", "låtar", "أغنية", "曲", "곡", "首歌曲",
            "गाने", "lagu", "bài hát", "τραγούδια",
        ],
        "hr" => &[
            "hr", "sa", "Std.", "h", "h", "h", "h", "ч", "год", "godz.", "u", "tim",
            "س", "時間", "시간", "小时", "घं", "jam", "giờ", "ώρ",
        ],
        "min" => &[
            "min", "dk", "Min.", "min", "min", "min", "min", "мин", "хв", "min", "min",
            "min", "د", "分", "분", "分钟", "मि", "mnt", "phút", "λεπ",
        ],
        "Ready to play" => &[
            "Ready to play", "Çalmaya hazır", "Bereit zur Wiedergabe", "Prêt à écouter",
            "Listo para reproducir", "Pronto per riprodurre", "Pronto para tocar",
            "Готов к воспроизведению", "Готово до відтворення", "Gotowy do odtwarzania",
            "Klaar om af te spelen", "Redo att spela", "جاهز للتشغيل", "再生準備完了",
            "재생 준비 완료", "准备就绪", "चलाने के लिए तैयार", "Siap diputar",
            "Sẵn sàng phát", "Έτοιμο για αναπαραγωγή",
        ],
        "monthly listeners" => &[
            "monthly listeners", "aylık dinleyici", "monatliche Hörer", "auditeurs mensuels",
            "oyentes mensuales", "ascoltatori mensili", "ouvintes mensais", "слушателей в месяц",
            "слухачів за місяць", "słuchaczy miesięcznie", "maandelijkse luisteraars",
            "lyssnare per månad", "مستمع شهرياً", "月間リスナー", "월별 리스너", "月听众",
            "मासिक श्रोता", "pendengar bulanan", "người nghe hàng tháng", "μηνιαίοι ακροατές",
        ],
        "Popular" => &[
            "Popular", "Popüler", "Beliebt", "Populaires", "Populares", "Popolari", "Populares",
            "Популярные", "Популярні", "Popularne", "Populair", "Populära", "الأكثر شهرة",
            "人気", "인기", "热门", "लोकप्रिय", "Populer", "Phổ biến", "Δημοφιλή",
        ],
        "About" => &[
            "About", "Hakkında", "Über", "À propos", "Acerca de", "Informazioni", "Sobre",
            "О музыканте", "Про виконавця", "Informacje", "Over", "Om", "نبذة", "概要",
            "정보", "简介", "परिचय", "Tentang", "Giới thiệu", "Σχετικά",
        ],
        "About the artist" => &[
            "About the artist", "Sanatçı hakkında", "Über den Künstler", "À propos de l'artiste",
            "Sobre el artista", "Informazioni sull'artista", "Sobre o artista", "Об исполнителе",
            "Про виконавця", "O wykonawcy", "Over de artiest", "Om artisten", "عن الفنان",
            "アーティストについて", "아티스트 정보", "关于艺人", "कलाकार के बारे में",
            "Tentang artis", "Về nghệ sĩ", "Σχετικά με τον καλλιτέχνη",
        ],
        "Read more" => &[
            "Read more", "Daha fazla oku", "Mehr anzeigen", "Voir plus", "Leer más",
            "Leggi di più", "Ler mais", "Подробнее", "Читати далі", "Czytaj więcej",
            "Meer lezen", "Läs mer", "اقرأ المزيد", "もっと見る", "더 보기", "展开阅读",
            "और पढ़ें", "Baca selengkapnya", "Xem thêm", "Διαβάστε περισσότερα",
        ],
        "Show less" => &[
            "Show less", "Daha az göster", "Weniger anzeigen", "Voir moins", "Mostrar menos",
            "Mostra meno", "Mostrar menos", "Свернуть", "Згорнути", "Pokaż mniej",
            "Minder tonen", "Visa mindre", "عرض أقل", "閉じる", "접기", "收起",
            "कम दिखाएं", "Tampilkan lebih sedikit", "Thu gọn", "Εμφάνιση λιγότερων",
        ],
        "Previous" => &[
            "Previous", "Önceki", "Zurück", "Précédent", "Anterior", "Precedente", "Anterior",
            "Назад", "Назад", "Poprzednia", "Vorige", "Föregående", "السابق", "前へ",
            "이전", "上一页", "पिछला", "Sebelumnya", "Trước", "Προηγούμενο",
        ],
        "Next page" => &[
            "Next page", "Sonraki sayfa", "Nächste Seite", "Page suivante", "Página siguiente",
            "Pagina successiva", "Próxima página", "Следующая", "Наступна", "Następna strona",
            "Volgende pagina", "Nästa sida", "الصفحة التالية", "次のページ", "다음 페이지",
            "下一页", "अगला पृष्ठ", "Halaman berikutnya", "Trang sau", "Επόμενη σελίδα",
        ],

        // Podcast Categories
        "Comedy" => &[
            "Comedy", "Komedi", "Comedy", "Comédie", "Comedia", "Commedia", "Comédia",
            "Комедия", "Комедія", "Komedia", "Komedie", "Komedi", "كوميديا", "コメディ",
            "코미디", "喜剧", "कॉमेडी", "Komedi", "Hài kịch", "Κωμωδία",
        ],
        "News" => &[
            "News", "Haberler", "Nachrichten", "Actualités", "Noticias", "Notizie", "Notícias",
            "Новости", "Новини", "Wiadomości", "Nieuws", "Nyheter", "الأخبار", "ニュース",
            "뉴스", "新闻", "समाचार", "Berita", "Tin tức", "Ειδήσεις",
        ],
        "Technology" => &[
            "Technology", "Teknoloji", "Technologie", "Technologie", "Tecnología", "Tecnologia",
            "Tecnologia", "Технологии", "Технології", "Technologia", "Technologie", "Teknik",
            "التكنولوجيا", "テクノロジー", "기술", "科技", "प्रौद्योगिकी", "Teknologi",
            "Công nghệ", "Τεχνολογία",
        ],
        "True Crime" => &[
            "True Crime", "Gerçek Suç", "True Crime", "Faits divers", "Crimen real",
            "True Crime", "Crimes reais", "Тру-крайм", "Тру-крайм", "Kryminał", "True Crime",
            "True Crime", "جرائم حقيقية", "実録犯罪", "범죄 실화", "真实犯罪", "सच्चे अपराध",
            "Kriminal Nyata", "Tội phạm có thật", "Αληθινά εγκλήματα",
        ],
        "Science" => &[
            "Science", "Bilim", "Wissenschaft", "Science", "Ciencia", "Scienza", "Ciência",
            "Наука", "Наука", "Nauka", "Wetenschap", "Vetenskap", "العلوم", "科学", "과학",
            "科学", "विज्ञान", "Sains", "Khoa học", "Επιστήμη",
        ],
        "History" => &[
            "History", "Tarih", "Geschichte", "Histoire", "Historia", "Storia", "História",
            "История", "Історія", "Historia", "Geschiedenis", "Historia", "التاريخ", "歴史",
            "역사", "历史", "इतिहास", "Sejarah", "Lịch sử", "Ιστορία",
        ],
        "Business" => &[
            "Business", "İş Dünyası", "Wirtschaft", "Affaires", "Negocios", "Business",
            "Negócios", "Бизнес", "Бізнес", "Biznes", "Zakelijk", "Ekonomi", "الأعمال",
            "ビジネス", "비즈니스", "商业", "व्यवसाय", "Bisnis", "Kinh doanh", "Επιχειρήσεις",
        ],
        "Sports" => &[
            "Sports", "Spor", "Sport", "Sports", "Deportes", "Sport", "Esportes", "Спорт",
            "Спорт", "Sport", "Sport", "Sport", "الرياضة", "スポーツ", "스포츠", "体育",
            "खेल", "Olahraga", "Thể thao", "Αθλητικά",
        ],
        "Health" => &[
            "Health", "Sağlık", "Gesundheit", "Santé", "Salud", "Salute", "Saúde",
            "Здоровье", "Здоров'я", "Zdrowie", "Gezondheid", "Hälsa", "الصحة", "健康",
            "건강", "健康", "स्वास्थ्य", "Kesehatan", "Sức khỏe", "Υγεία",
        ],
        "Society" => &[
            "Society", "Toplum", "Gesellschaft", "Société", "Sociedad", "Società", "Sociedade",
            "Общество", "Суспільство", "Społeczeństwo", "Samenleving", "Samhälle", "المجتمع",
            "社会", "사회", "社会", "समाज", "Masyarakat", "Xã hội", "Κοινωνία",
        ],
        "Stories" => &[
            "Stories", "Hikayeler", "Geschichten", "Histoires", "Historias", "Storie",
            "Histórias", "Истории", "Історії", "Opowieści", "Verhalen", "Berättelser",
            "قصص", "ストーリー", "이야기", "故事", "कहानियाँ", "Cerita", "Câu chuyện", "Ιστορίες",
        ],

        // Context Menus & Dialogs
        "Open" => &[
            "Open", "Aç", "Öffnen", "Ouvrir", "Abrir", "Apri", "Abrir", "Открыть",
            "Відкрити", "Otwórz", "Openen", "Öppna", "فتح", "開く", "열기", "打开",
            "खोलें", "Buka", "Mở", "Άνοιγμα",
        ],
        "Pin to library" => &[
            "Pin to library", "Kitaplığa sabitle", "In Bibliothek anpinnen",
            "Épingler dans la bibliothèque", "Fijar en biblioteca", "Fissa in libreria",
            "Fixar na biblioteca", "Закрепить в медиатеке", "Закріпити в бібліотеці",
            "Przypnij do biblioteki", "Vastmaken", "Fäst i biblioteket", "تثبيت في المكتبة",
            "ライブラリにピン留め", "라이브러리에 고정", "固定到音乐库", "लाइब्रेरी में पिन करें",
            "Sematkan ke koleksi", "Ghim vào thư viện", "Καρφίτσωμα στη βιβλιοθήκη",
        ],
        "Unpin" => &[
            "Unpin", "Sabitlemeyi kaldır", "Lösen", "Désépingler", "Desfijar", "Rimuovi",
            "Desafixar", "Открепить", "Відкріпити", "Odepnij", "Losmaken", "Lossa",
            "إلغاء التثبيت", "ピン留め解除", "고정 해제", "取消固定", "अनपिन करें",
            "Lepas sematan", "Bỏ ghim", "Ξεκαρφίτσωμα",
        ],
        "Move to:" => &[
            "Move to:", "Şuraya taşı:", "Verschieben nach:", "Déplacer vers :",
            "Mover a:", "Sposta in:", "Mover para:", "Переместить в:", "Перемістити до:",
            "Przenieś do:", "Verplaatsen naar:", "Flytta till:", "نقل إلى:", "移動先:",
            "이동:", "移动到:", "यहाँ ले जाएँ:", "Pindahkan ke:", "Chuyển đến:", "Μετακίνηση σε:",
        ],
        "Edit details" => &[
            "Edit details", "Ayrıntıları düzenle", "Details bearbeiten", "Modifier les détails",
            "Editar detalles", "Modifica dettagli", "Editar detalhes", "Изменить сведения",
            "Редагувати деталі", "Edytuj szczegóły", "Details bewerken", "Redigera detaljer",
            "تعديل التفاصيل", "詳細を編集", "세부 정보 편집", "编辑详情", "विवरण संपादित करें",
            "Edit detail", "Chỉnh sửa chi tiết", "Επεξεργασία λεπτομερειών",
        ],
        "Make public" => &[
            "Make public", "Herkese açık yap", "Öffentlich machen", "Rendre publique",
            "Hacer pública", "Rendi pubblica", "Tornar pública", "Сделать открытым",
            "Зробити публічним", "Ustaw jako publiczną", "Openbaar maken", "Gör offentlig",
            "جعلها عامة", "公開にする", "공개로 전환", "设为公开", "सार्वजनिक करें",
            "Jadikan publik", "Đặt công khai", "Κάνε δημόσια",
        ],
        "Make private" => &[
            "Make private", "Gizli yap", "Privat machen", "Rendre privée", "Hacer privada",
            "Rendi privata", "Tornar privada", "Сделать приватным", "Зробити приватним",
            "Ustaw jako prywatną", "Privé maken", "Gör privat", "جعلها خاصة", "非公開にする",
            "비공개로 전환", "设为私密", "निजी करें", "Jadikan pribadi", "Đặt riêng tư",
            "Κάνε ιδιωτική",
        ],
        "Delete playlist" => &[
            "Delete playlist", "Çalma listesini sil", "Playlist löschen", "Supprimer la playlist",
            "Eliminar playlist", "Elimina playlist", "Excluir playlist", "Удалить плейлист",
            "Видалити плейлист", "Usuń playlistę", "Afspeellijst verwijderen", "Ta bort spellista",
            "حذف قائمة التشغيل", "プレイリストを削除", "플레이리스트 삭제", "删除歌单",
            "प्लेलिस्ट हटाएं", "Hapus playlist", "Xóa danh sách phát", "Διαγραφή λίστας",
        ],
        "Play next" => &[
            "Play next", "Sonraki çal", "Als Nächstes abspielen", "Lire ensuite",
            "Reproducir a continuación", "Riproduci successivo", "Tocar a seguir",
            "Воспроизвести следующим", "Відтворити наступним", "Odtwórz jako następny",
            "Hierna afspelen", "Spela härnäst", "تشغيل التالي", "次に再生", "다음에 재생",
            "下一首播放", "अगला चलाएं", "Putar berikutnya", "Phát tiếp theo", "Αναπαραγωγή επόμενου",
        ],
        "Add to playlist" => &[
            "Add to playlist", "Çalma listesine ekle", "Zur Playlist hinzufügen",
            "Ajouter à une playlist", "Añadir a playlist", "Aggiungi alla playlist",
            "Adicionar à playlist", "Добавить в плейлист", "Додати в плейлист",
            "Dodaj do playlisty", "Toevoegen aan afspeellijst", "Lägg till i spellista",
            "إضافة إلى قائمة تشغيل", "プレイリストに追加", "플레이리스트에 추가", "添加到歌单",
            "प्लेलिस्ट में जोड़ें", "Tambahkan ke playlist", "Thêm vào danh sách phát",
            "Προσθήκη σε λίστα",
        ],
        "Add to Liked Songs" => &[
            "Add to Liked Songs", "Beğenilen Şarkılara ekle", "Zu Lieblingssongs hinzufügen",
            "Ajouter aux Titres likés", "Guardar en Canciones que te gustan",
            "Salva nei brani che ti piacciono", "Salvar em Músicas Curtidas",
            "Добавить в любимые", "Додати в улюблені", "Dodaj do polubionych",
            "Toevoegen aan favorieten", "Lägg till i Gillade låtar", "إضافة إلى المعجب بها",
            "お気に入りに追加", "좋아요 표시한 곡에 추가", "添加到喜欢", "पसंदीदा गानों में जोड़ें",
            "Simpan ke Lagu yang Disukai", "Thêm vào bài hát đã thích", "Προσθήκη στα αγαπημένα",
        ],
        "Remove from Liked Songs" => &[
            "Remove from Liked Songs", "Beğenilenlerden kaldır", "Aus Lieblingssongs entfernen",
            "Supprimer des Titres likés", "Quitar de Canciones que te gustan",
            "Rimuovi dai brani che ti piacciono", "Remover de Músicas Curtidas",
            "Удалить из любимых", "Видалити з улюблених", "Usuń z polubionych",
            "Verwijderen uit favorieten", "Ta bort från Gillade låtar", "إزالة من المعجب بها",
            "お気に入りから削除", "좋아요 표시한 곡에서 제거", "从喜欢中移除",
            "पसंदीदा गानों से हटाएं", "Hapus dari Lagu yang Disukai", "Xóa khỏi bài hát đã thích",
            "Κατάργηση από αγαπημένα",
        ],
        "Sleep timer" => &[
            "Sleep timer", "Uyku zamanlayıcısı", "Sleep-Timer", "Minuteur de veille",
            "Temporizador", "Timer spegnimento", "Temporizador", "Таймер сна", "Таймер сну",
            "Wyłącznik czasowy", "Slaaptimer", "Insomningstimer", "مؤقت النوم", "スリープタイマー",
            "취침 타이머", "睡眠定时", "स्लीप टाइमर", "Pengatur waktu tidur", "Hẹn giờ tắt",
            "Χρονοδιακόπτης ύπνου",
        ],
        "Go to track radio" => &[
            "Go to track radio", "Şarkı radyosuna git", "Zum Song-Radio", "Accéder à la radio du titre",
            "Ir a la radio de la canción", "Vai a radio del brano", "Ir para o rádio da música",
            "Перейти к радио по треку", "Перейти до радіо треку", "Przejdź do radia utworu",
            "Ga naar nummerradio", "Gå till låtradio", "الانتقال إلى راديو الأغنية",
            "ソングラジオへ移動", "곡 라디오로 이동", "前往歌曲电台", "गाने के रेडियो पर जाएं",
            "Buka radio lagu", "Đi tới radio bài hát", "Ραδιόφωνο κομματιού",
        ],
        "Go to artist radio" => &[
            "Go to artist radio", "Sanatçı radyosuna git", "Zum Künstler-Radio",
            "Accéder à la radio de l'artiste", "Ir a la radio del artista",
            "Vai a radio dell'artista", "Ir para o rádio do artista", "Радио по исполнителю",
            "Радіо виконавця", "Przejdź do radia wykonawcy", "Ga naar artiestradio",
            "Gå till artistradio", "راديو الفنان", "アーティストラジオへ", "아티스트 라디오로 이동",
            "前往艺人电台", "कलाकार रेडियो पर जाएं", "Buka radio artis", "Đi tới radio nghệ sĩ",
            "Ραδιόφωνο καλλιτέχνη",
        ],
        "Go to artist" => &[
            "Go to artist", "Sanatçıya git", "Zum Künstler", "Accéder à l'artiste",
            "Ir al artista", "Vai all'artista", "Ir para o artista", "Перейти к исполнителю",
            "Перейти до виконавця", "Przejdź do wykonawcy", "Ga naar artiest", "Gå till artist",
            "الانتقال إلى الفنان", "アーティストへ移動", "아티스트로 이동", "前往艺人主页",
            "कलाकार पर जाएं", "Buka artis", "Đi tới nghệ sĩ", "Μετάβαση στον καλλιτέχνη",
        ],
        "Go to album" => &[
            "Go to album", "Albüme git", "Zum Album", "Accéder à l'album", "Ir al álbum",
            "Vai all'album", "Ir para o álbum", "Перейти к альбому", "Перейти до альбому",
            "Przejdź do albumu", "Ga naar album", "Gå till album", "الانتقال إلى الألبوم",
            "アルバムへ移動", "앨범으로 이동", "前往专辑", "एल्बम पर जाएं", "Buka album",
            "Đi tới album", "Μετάβαση στο άλμπουμ",
        ],
        "View credits" => &[
            "View credits", "Emeği geçenleri gör", "Mitwirkende anzeigen", "Afficher les crédits",
            "Ver créditos", "Visualizza crediti", "Mostrar créditos", "Сведения о треке",
            "Відомості про трек", "Pokaż twórców", "Credits bekijken", "Visa medverkande",
            "عرض الحقوق", "クレジットを表示", "크레딧 보기", "查看制作人员", "क्रेडिट देखें",
            "Lihat kredit", "Xem thông tin đóng góp", "Προβολή συντελεστών",
        ],
        "Share" => &[
            "Share", "Paylaş", "Teilen", "Partager", "Compartir", "Condividi", "Compartilhar",
            "Поделиться", "Поділитися", "Udostępnij", "Delen", "Dela", "مشاركة", "シェア",
            "공유", "分享", "शेयर करें", "Bagikan", "Chia sẻ", "Κοινοποίηση",
        ],
        "Follow" => &[
            "Follow", "Takip et", "Folgen", "Suivre", "Seguir", "Segui", "Seguir",
            "Подписаться", "Підписатися", "Obserwuj", "Volgen", "Följ", "متابعة",
            "フォロー", "팔로우", "关注", "फ़ॉलो करें", "Ikuti", "Theo dõi", "Ακολούθησε",
        ],
        "Unfollow" => &[
            "Unfollow", "Takibi bırak", "Entfolgen", "Ne plus suivre", "Dejar de seguir",
            "Non seguire più", "Deixar de seguir", "Отписаться", "Відписатися",
            "Przestań obserwować", "Ontvolgen", "Sluta följa", "إلغاء المتابعة",
            "フォロー解除", "팔로우 취소", "取消关注", "अनफ़ॉलो करें", "Berhenti mengikuti",
            "Bỏ theo dõi", "Διακοπή παρακολούθησης",
        ],
        "Don't play this artist" => &[
            "Don't play this artist", "Bu sanatçıyı çalma", "Diesen Künstler nicht spielen",
            "Ne pas écouter cet artiste", "No reproducir a este artista", "Non riprodurre questo artista",
            "Não tocar este artista", "Не включать этого исполнителя", "Не вмикати цього виконавця",
            "Nie odtwarzaj tego wykonawcy", "Speel deze artiest niet af", "Spela inte denna artist",
            "عدم تشغيل هذا الفنان", "このアーティストを再生しない", "이 아티스트 재생 안 함",
            "不播放此艺人", "इस कलाकार को न चलाएं", "Jangan putar artis ini",
            "Không phát nghệ sĩ này", "Να μην αναπαράγεται αυτός ο καλλιτέχνης",
        ],
        "Allow this artist" => &[
            "Allow this artist", "Bu sanatçıya izin ver", "Diesen Künstler erlauben",
            "Autoriser cet artiste", "Permitir este artista", "Consenti questo artista",
            "Permitir este artista", "Разрешить исполнителя", "Дозволити виконавця",
            "Zezwól na wykonawcę", "Deze artiest toestaan", "Tillåt denna artist",
            "السماح بهذا الفنان", "このアーティストを許可", "이 아티스트 허용",
            "允许播放此艺人", "इस कलाकार को अनुमति दें", "Izinkan artis ini",
            "Cho phép nghệ sĩ này", "Επιτρέπεται αυτός ο καλλιτέχνης",
        ],
        "Report" => &[
            "Report", "Bildir", "Melden", "Signaler", "Denunciar", "Segnala", "Denunciar",
            "Пожаловаться", "Поскаржитися", "Zgłoś", "Rapporteren", "Anmäl", "إبلاغ",
            "報告", "신고", "举报", "रिपोर्ट करें", "Laporkan", "Báo cáo", "Αναφορά",
        ],
        "Open folder" => &[
            "Open folder", "Klasörü aç", "Ordner öffnen", "Ouvrir le dossier", "Abrir carpeta",
            "Apri cartella", "Abrir pasta", "Открыть папку", "Відкрити папку", "Otwórz folder",
            "Map openen", "Öppna mapp", "فتح المجلد", "フォルダを開く", "폴더 열기", "打开文件夹",
            "फ़ोल्डर खोलें", "Buka folder", "Mở thư mục", "Άνοιγμα φακέλου",
        ],
        "Rename" => &[
            "Rename", "Yeniden adlandır", "Umbenennen", "Renommer", "Renombrar", "Rinomina",
            "Renomear", "Переименовать", "Перейменувати", "Zmień nazwę", "Hernoemen", "Byt namn",
            "إعادة تسمية", "名前を変更", "이름 바꾸기", "重命名", "नाम बदलें", "Ubah nama",
            "Đổi tên", "Μετονομασία",
        ],
        "Delete folder" => &[
            "Delete folder", "Klasörü sil", "Ordner löschen", "Supprimer le dossier",
            "Eliminar carpeta", "Elimina cartella", "Excluir pasta", "Удалить папку",
            "Видалити папку", "Usuń folder", "Map verwijderen", "Ta bort mapp", "حذف المجلد",
            "フォルダを削除", "폴더 삭제", "删除文件夹", "फ़ोल्डर हटाएं", "Hapus folder",
            "Xóa thư mục", "Διαγραφή φακέλου",
        ],
        "New playlist" => &[
            "New playlist", "Yeni çalma listesi", "Neue Playlist", "Nouvelle playlist",
            "Nueva playlist", "Nuova playlist", "Nova playlist", "Новый плейлист",
            "Новий плейлист", "Nowa playlista", "Nieuwe afspeellijst", "Ny spellista",
            "قائمة تشغيل جديدة", "新規プレイリスト", "새 플레이리스트", "新建歌单",
            "नई प्लेलिस्ट", "Playlist baru", "Danh sách phát mới", "Νέα λίστα",
        ],
        "New folder" => &[
            "New folder", "Yeni klasör", "Neuer Ordner", "Nouveau dossier", "Nueva carpeta",
            "Nuova cartella", "Nova pasta", "Новая папка", "Нова папка", "Nowy folder",
            "Nieuwe map", "Ny mapp", "مجلد جديد", "新規フォルダ", "새 폴더", "新建文件夹",
            "नया फ़ोल्डर", "Folder baru", "Thư mục mới", "Νέος φάκελος",
        ],
        "Remove from library" => &[
            "Remove from library", "Kitaplıktan kaldır", "Aus Bibliothek entfernen",
            "Supprimer de la bibliothèque", "Quitar de tu biblioteca", "Rimuovi dalla libreria",
            "Remover da biblioteca", "Удалить из медиатеки", "Видалити з бібліотеки",
            "Usuń z biblioteki", "Verwijderen uit bibliotheek", "Ta bort från bibliotek",
            "إزالة من المكتبة", "ライブラリから削除", "라이브러리에서 제거", "从音乐库移除",
            "लाइब्रेरी से हटाएं", "Hapus dari koleksi", "Xóa khỏi thư viện",
            "Κατάργηση από βιβλιοθήκη",
        ],
        "Remove from playlist" => &[
            "Remove from playlist", "Çalma listesinden kaldır", "Aus Playlist entfernen",
            "Supprimer de la playlist", "Quitar de la playlist", "Rimuovi dalla playlist",
            "Remover da playlist", "Удалить из плейлиста", "Видалити з плейлиста",
            "Usuń z playlisty", "Verwijderen uit afspeellijst", "Ta bort från spellista",
            "إزالة من القائمة", "プレイリストから削除", "플레이리스트에서 제거", "从歌单中移除",
            "प्लेलिस्ट से हटाएं", "Hapus dari playlist", "Xóa khỏi danh sách phát",
            "Κατάργηση από λίστα",
        ],
        "Move up" => &[
            "Move up", "Yukarı taşı", "Nach oben", "Monter", "Subir", "Sposta su",
            "Mover para cima", "Вверх", "Вгору", "W górę", "Omhoog", "Flytta upp",
            "نقل لأعلى", "上へ移動", "위로 이동", "上移", "ऊपर ले जाएं", "Naikkan",
            "Di chuyển lên", "Μετακίνηση πάνω",
        ],
        "Move to top" => &[
            "Move to top", "En üste taşı", "Ganz nach oben", "Placer en haut", "Mover al inicio",
            "Sposta in cima", "Mover para o topo", "В начало", "На початок", "Na samą górę",
            "Naar boven", "Flytta överst", "نقل إلى الأعلى", "一番上へ", "맨 위로 이동",
            "移到顶部", "शीर्ष पर ले जाएं", "Ke paling atas", "Lên đầu", "Στην κορυφή",
        ],
        "Move down" => &[
            "Move down", "Aşağı taşı", "Nach unten", "Descendre", "Bajar", "Sposta giù",
            "Mover para baixo", "Вниз", "Вниз", "W dół", "Omlaag", "Flytta ner",
            "نقل لأسفل", "下へ移動", "아래로 이동", "下移", "नीचे ले जाएं", "Turunkan",
            "Di chuyển xuống", "Μετακίνηση κάτω",
        ],
        "Move to bottom" => &[
            "Move to bottom", "En alta taşı", "Ganz nach unten", "Placer en bas", "Mover al final",
            "Sposta in fondo", "Mover para o final", "В конец", "У кінець", "Na sam dół",
            "Naar beneden", "Flytta nederst", "نقل إلى الأسفل", "一番下へ", "맨 아래로 이동",
            "移到底部", "सबसे नीचे ले जाएं", "Ke paling bawah", "Xuống cuối", "Στο τέλος",
        ],
        "Top of library" => &[
            "Top of library", "Kitaplığın üstü", "Anfang der Bibliothek", "Haut de la bibliothèque",
            "Inicio de biblioteca", "In cima alla libreria", "Topo da biblioteca",
            "В начало медиатеки", "На початок бібліотеки", "Góra biblioteki",
            "Bovenkant bibliotheek", "Överst i biblioteket", "أعلى المكتبة", "ライブラリの先頭",
            "라이브러리 맨 위", "音乐库顶部", "लाइब्रेरी का शीर्ष", "Atas koleksi",
            "Đầu thư viện", "Κορυφή βιβλιοθήκης",
        ],
        "Bottom of library" => &[
            "Bottom of library", "Kitaplığın altı", "Ende der Bibliothek", "Bas de la bibliothèque",
            "Final de biblioteca", "In fondo alla libreria", "Fim da biblioteca",
            "В конец медиатеки", "В кінець бібліотеки", "Dół biblioteki",
            "Onderkant bibliotheek", "Nederst i biblioteket", "أسفل المكتبة", "ライブラリの末尾",
            "라이브러리 맨 아래", "音乐库底部", "लाइब्रेरी का निचला भाग", "Bawah koleksi",
            "Cuối thư viện", "Κάτω μέρος βιβλιοθήκης",
        ],
        "Add folder" => &[
            "Add folder", "Klasör ekle", "Ordner hinzufügen", "Ajouter un dossier",
            "Añadir carpeta", "Aggiungi cartella", "Adicionar pasta", "Добавить папку",
            "Додати папку", "Dodaj folder", "Map toevoegen", "Lägg till mapp", "إضافة مجلد",
            "フォルダを追加", "폴더 추가", "添加文件夹", "फ़ोल्डर जोड़ें", "Tambah folder",
            "Thêm thư mục", "Προσθήκη φακέλου",
        ],
        "Artwork" => &[
            "Artwork", "Kapak", "Cover", "Pochette", "Portada", "Copertina", "Capa",
            "Обложка", "Обкладинка", "Okładka", "Hoes", "Omslag", "الغلاف", "アートワーク",
            "앨범 아트", "封面", "आर्टवर्क", "Sampul", "Ảnh bìa", "Εξώφυλλο",
        ],
        "Artist & credits" => &[
            "Artist & credits", "Sanatçı ve künye", "Künstler & Mitwirkende",
            "Artiste et crédits", "Artista y créditos", "Artista e crediti",
            "Artista e créditos", "Исполнитель и сведения", "Виконавець і відомості",
            "Wykonawca i twórcy", "Artiest & credits", "Artist & medverkande",
            "الفنان والحقوق", "アーティストとクレジット", "아티스트 및 크레딧",
            "艺人及制作人员", "कलाकार और क्रेडिट", "Artis & kredit", "Nghệ sĩ & thông tin",
            "Καλλιτέχνης και συντελεστές",
        ],
        "Track options" => &[
            "Track options", "Şarkı seçenekleri", "Song-Optionen", "Options du titre",
            "Opciones de canción", "Opzioni brano", "Opções da faixa", "Параметры трека",
            "Параметри треку", "Opcje utworu", "Nummeropties", "Låtalternativ", "خيارات المقطع",
            "曲のオプション", "곡 옵션", "歌曲选项", "ट्रैक विकल्प", "Opsi lagu",
            "Tùy chọn bài hát", "Επιλογές κομματιού",
        ],
        "Back to library" => &[
            "Back to library", "Kitaplığa dön", "Zurück zur Bibliothek", "Retour à la bibliothèque",
            "Volver a biblioteca", "Torna alla libreria", "Voltar à biblioteca",
            "Назад в медиатеку", "Назад до бібліотеки", "Powrót do biblioteki",
            "Terug naar bibliotheek", "Tillbaka till biblioteket", "العودة للمكتبة",
            "ライブラリに戻る", "라이브러리로 돌아가기", "返回音乐库", "लाइब्रेरी पर वापस जाएं",
            "Kembali ke koleksi", "Quay lại thư viện", "Πίσω στη βιβλιοθήκη",
        ],
        "Choose a song" => &[
            "Choose a song", "Bir şarkı seç", "Wähle einen Song", "Choisissez un titre",
            "Elige una canción", "Scegli un brano", "Escolha uma música", "Выберите трек",
            "Виберіть пісню", "Wybierz utwór", "Kies een nummer", "Välj en låt", "اختر أغنية",
            "曲を選択", "곡을 선택하세요", "选择一首歌曲", "एक गाना चुनें", "Pilih lagu",
            "Chọn một bài hát", "Επίλεξε τραγούδι",
        ],
        "Like" => &[
            "Like", "Beğen", "Gefällt mir", "J'aime", "Me gusta", "Mi piace", "Curtir",
            "Нравится", "Подобається", "Lubię to", "Leuk", "Gilla", "إعجاب", "いいね",
            "좋아요", "喜欢", "पसंद करें", "Suka", "Thích", "Μου αρέσει",
        ],
        "Clear cache" => &[
            "Clear cache", "Önbelleği temizle", "Cache leeren", "Vider le cache",
            "Borrar caché", "Svuota cache", "Limpar cache", "Очистить кэш", "Очистити кеш",
            "Wyczyść pamięć", "Cache wissen", "Rensa cache", "مسح التخزين المؤقت",
            "キャッシュを削除", "캐시 지우기", "清除缓存", "कैश साफ़ करें", "Hapus cache",
            "Xóa bộ đệm", "Εκκαθάριση cache",
        ],
        "Share listening activity" => &[
            "Share listening activity", "Dinleme etkinliğini paylaş", "Höraktivität teilen",
            "Partager l'activité d'écoute", "Compartir actividad de escucha",
            "Condividi attività di ascolto", "Compartilhar atividade", "Показывать активность",
            "Показувати активність", "Udostępniaj aktywność", "Luisteractiviteit delen",
            "Dela lyssningsaktivitet", "مشاركة نشاط الاستماع", "再生中の曲を共有",
            "감상 활동 공유", "共享收听动态", "सुनने की गतिविधि साझा करें",
            "Bagikan aktivitas mendengarkan", "Chia sẻ hoạt động nghe nhạc",
            "Κοινοποίηση δραστηριότητας ακρόασης",
        ],
        "Signed in with Spotify" => &[
            "Signed in with Spotify", "Spotify ile giriş yapıldı", "Mit Spotify angemeldet",
            "Connecté avec Spotify", "Conectado con Spotify", "Connesso con Spotify",
            "Conectado ao Spotify", "Вход выполнен через Spotify", "Увійшли через Spotify",
            "Zalogowano przez Spotify", "Ingelogd met Spotify", "Inloggad med Spotify",
            "تم تسجيل الدخول عبر Spotify", "Spotify でサインイン済み", "Spotify로 로그인됨",
            "已使用 Spotify 登录", "Spotify से साइन इन है", "Masuk dengan Spotify",
            "Đã đăng nhập bằng Spotify", "Συνδεδεμένος με Spotify",
        ],
        "Spotify account" => &[
            "Spotify account", "Spotify hesabı", "Spotify-Konto", "Compte Spotify",
            "Cuenta de Spotify", "Account Spotify", "Conta Spotify", "Аккаунт Spotify",
            "Акаунт Spotify", "Konto Spotify", "Spotify-account", "Spotify-konto",
            "حساب Spotify", "Spotify アカウント", "Spotify 계정", "Spotify 账号",
            "Spotify खाता", "Akun Spotify", "Tài khoản Spotify", "Λογαριασμός Spotify",
        ],
        "View owner" => &[
            "View owner", "Sahibini gör", "Ersteller anzeigen", "Voir le créateur",
            "Ver propietario", "Vedi proprietario", "Ver criador", "Открыть автора",
            "Переглянути автора", "Zobacz autora", "Maker bekijken", "Visa skapare",
            "عرض المالك", "作成者を表示", "작성자 보기", "查看创建者", "मालिक देखें",
            "Lihat pemilik", "Xem chủ sở hữu", "Προβολή δημιουργού",
        ],
        "Sign out of Spotirs?" => &[
            "Sign out of Spotirs?", "Spotirs'dan çıkış yapılsın mı?", "Von Spotirs abmelden?",
            "Se déconnecter de Spotirs ?", "¿Cerrar sesión en Spotirs?", "Uscire da Spotirs?",
            "Sair do Spotirs?", "Выйти из Spotirs?", "Вийти з Spotirs?", "Wylogować z Spotirs?",
            "Uitloggen bij Spotirs?", "Logga ut från Spotirs?", "تسجيل الخروج من Spotirs؟",
            "Spotirs からサインアウトしますか？", "Spotirs에서 로그아웃할까요?", "退出登录 Spotirs？",
            "Spotirs से साइन आउट करें?", "Keluar dari Spotirs?", "Đăng xuất khỏi Spotirs?",
            "Αποσύνδεση από το Spotirs;",
        ],
        "Cancel" => &[
            "Cancel", "İptal", "Abbrechen", "Annuler", "Cancelar", "Annulla", "Cancelar",
            "Отмена", "Скасувати", "Anuluj", "Annuleren", "Avbryt", "إلغاء", "キャンセル",
            "취소", "取消", "रद्द करें", "Batal", "Hủy", "Ακύρωση",
        ],
        "Delete" => &[
            "Delete", "Sil", "Löschen", "Supprimer", "Eliminar", "Elimina", "Excluir",
            "Удалить", "Видалити", "Usuń", "Verwijderen", "Ta bort", "حذف", "削除",
            "삭제", "删除", "हटाएं", "Hapus", "Xóa", "Διαγραφή",
        ],
        "Equalizer" => &[
            "Equalizer", "Ekolayzer", "Equalizer", "Égaliseur", "Ecualizador", "Equalizzatore",
            "Equalizador", "Эквалайзер", "Еквалайзер", "Korektor", "Equalizer", "Equalizer",
            "المعادل", "イコライザー", "이퀄라이저", "均衡器", "इक्वलाइज़र", "Equalizer",
            "Bộ chỉnh âm", "Ισοσταθμιστής",
        ],
        "Your shows" => &[
            "Your shows", "Programların", "Deine Shows", "Vos émissions", "Tus programas",
            "I tuoi programmi", "Seus programas", "Ваши шоу", "Ваші шоу", "Twoje programy",
            "Jouw shows", "Dina program", "برامجك", "あなたの番組", "내 프로그램",
            "你的节目", "आपके शो", "Acara Anda", "Chương trình của bạn", "Οι εκπομπές σου",
        ],
        "Singles & EPs" => &[
            "Singles & EPs", "Tekliler ve EP'ler", "Singles & EPs", "Singles et EP",
            "Sencillos y EP", "Singoli ed EP", "Singles e EPs", "Синглы и EP", "Сингли та EP",
            "Single i EP", "Singles en EP's", "Singlar och EP", "الأغاني المنفردة",
            "シングルとEP", "싱글 및 EP", "单曲和 EP", "सिंगल्स और ईपी", "Singel & EP",
            "Đĩa đơn & EP", "Singles & EP",
        ],
        "Podcasts & shows" => &[
            "Podcasts & shows", "Podcastler ve programlar", "Podcasts & Shows",
            "Podcasts et émissions", "Podcasts y programas", "Podcast e programmi",
            "Podcasts e programas", "Подкасты и шоу", "Подкасти та шоу",
            "Podcasty i programy", "Podcasts en shows", "Podcaster och program",
            "البودكاست والبرامج", "ポッドキャストと番組", "팟캐스트 및 프로그램",
            "播客和节目", "पॉडकास्ट और शो", "Podcast & acara", "Podcast & chương trình",
            "Podcast και εκπομπές",
        ],
        "Connect" => &[
            "Connect", "Bağlan", "Verbinden", "Connecter", "Conectar", "Connetti", "Conectar",
            "Подключить", "Підключити", "Połącz", "Verbinden", "Anslut", "اتصال", "接続",
            "연결", "连接设备", "कनेक्ट करें", "Hubungkan", "Kết nối", "Σύνδεση",
        ],
        "Track details" => &[
            "Track details", "Şarkı ayrıntıları", "Titeldetails", "Détails du titre",
            "Detalles de la canción", "Dettagli brano", "Detalhes da faixa", "О треке",
            "Про трек", "Szczegóły utworu", "Nummerdetails", "Låtdetaljer", "تفاصيل الأغنية",
            "曲の詳細", "곡 정보", "歌曲详情", "ट्रैक विवरण", "Detail lagu", "Chi tiết bài hát",
            "Λεπτομέρειες κομματιού",
        ],
        "Next" => &[
            "Next", "Sonraki", "Weiter", "Suivant", "Siguiente", "Successivo", "Próximo",
            "Далее", "Далі", "Dalej", "Volgende", "Nästa", "التالي", "次へ", "다음", "下一首",
            "अगला", "Berikutnya", "Tiếp", "Επόμενο",
        ],
        "Reset" => &[
            "Reset", "Sıfırla", "Zurücksetzen", "Réinitialiser", "Restablecer", "Ripristina",
            "Redefinir", "Сбросить", "Скинути", "Resetuj", "Herstellen", "Återställ",
            "إعادة تعيين", "リセット", "초기화", "重置", "रीसेट", "Atur ulang", "Đặt lại",
            "Επαναφορά",
        ],
        "Wrapped" => &[
            "Wrapped", "Özet (Wrapped)", "Rückblick", "Rétrospective", "Resumen", "Riepilogo",
            "Resumo", "Итоги", "Підсумки", "Podsumowanie", "Overzicht", "Sammanfattning",
            "ملخصك", "まとめ", "요약", "年度总结", "सारांश", "Ringkasan", "Tổng kết",
            "Ανασκόπηση",
        ],
        "Daily" => &[
            "Daily", "Günlük", "Täglich", "Quotidien", "Diario", "Giornaliero", "Diário",
            "День", "День", "Dzień", "Dagelijks", "Dagligen", "يومي", "日間", "일간",
            "今日", "दैनिक", "Harian", "Hàng ngày", "Ημερήσια",
        ],
        "Weekly" => &[
            "Weekly", "Haftalık", "Wöchentlich", "Hebdomadaire", "Semanal", "Settimanale", "Semanal",
            "Неделя", "Тиждень", "Tydzień", "Wekelijks", "Veckovis", "أسبوعي", "週間", "주간",
            "本周", "साप्ताहिक", "Mingguan", "Hàng tuần", "Εβδομαδιαία",
        ],
        "Monthly" => &[
            "Monthly", "Aylık", "Monatlich", "Mensuel", "Mensual", "Mensile", "Mensal",
            "Месяц", "Місяць", "Miesiąc", "Maandelijks", "Månadsvis", "شهري", "月間", "월간",
            "本月", "मासिक", "Bulanan", "Hàng tháng", "Μηνιαία",
        ],
        "Yearly" => &[
            "Yearly", "Yıllık", "Jährlich", "Annuel", "Anual", "Annuale", "Anual",
            "Год", "Рік", "Rok", "Jaarlijks", "Årligen", "سنوي", "年間", "연간",
            "今年", "वार्षिक", "Tahunan", "Hàng năm", "Ετήσια",
        ],
        "All time" => &[
            "All time", "Tüm zamanlar", "Gesamt", "Tout", "Todo", "Sempre", "Todo tempo",
            "Всё время", "Весь час", "Cały czas", "Altijd", "Hela tiden", "كل الأوقات", "全期間", "전체",
            "全部", "सभी समय", "Sepanjang waktu", "Mọi lúc", "Όλων των εποχών",
        ],
        "Listening time" => &[
            "Listening time", "Dinleme süresi", "Hörzeit", "Temps d’écoute", "Tiempo de escucha",
            "Tempo di ascolto", "Tempo ouvindo", "Время прослушивания", "Час прослуховування",
            "Czas słuchania", "Luistertijd", "Lyssningstid", "وقت الاستماع", "再生時間", "청취 시간",
            "收听时长", "सुनने का समय", "Waktu mendengarkan", "Thời gian nghe", "Χρόνος ακρόασης",
        ],
        "Unique artists" => &[
            "Unique artists", "Farklı sanatçı", "Künstler", "Artistes uniques", "Artistas únicos",
            "Artisti unici", "Artistas únicos", "Исполнители", "Виконавці", "Artyści",
            "Unieke artiesten", "Unika artister", "فنانون", "アーティスト数", "아티스트 수",
            "收听艺人", "अद्वितीय कलाकार", "Artis unik", "Nghệ sĩ", "Μοναδικοί καλλιτέχνες",
        ],
        "Day streak" => &[
            "Day streak", "Gün serisi", "Tage-Serie", "Série de jours", "Racha de días",
            "Serie di giorni", "Sequência", "Серия дней", "Серія днів", "Seria dni",
            "Dagenreeks", "Dagssvit", "سلسلة الأيام", "連続日数", "연속 일수",
            "连续天数", "दिन की लकीर", "Runtutan hari", "Chuỗi ngày", "Σερί ημερών",
        ],
        "Scrobbling" => &[
            "Scrobbling", "Scrobbling", "Scrobbling", "Scrobbling", "Scrobbling", "Scrobbling",
            "Scrobbling", "Скробблинг", "Скробблінг", "Scrobbling", "Scrobbling", "Scrobbling",
            "Scrobbling", "スクロブル", "스크로블링", "同步记录", "स्क्रोबलिंग", "Scrobbling",
            "Scrobbling", "Scrobbling",
        ],
        "Active" => &[
            "Active", "Aktif", "Aktiv", "Actif", "Activo", "Attivo", "Ativo",
            "Активно", "Активно", "Aktywny", "Actief", "Aktiv", "نشط", "有効", "활성",
            "已开启", "सक्रिय", "Aktif", "Đang bật", "Ενεργό",
        ],
        "plays" => &[
            "plays", "dinleme", "Wiedergaben", "écoutes", "reproducciones", "ascolti", "reproduções",
            "прослушиваний", "прослуховувань", "odtworzeń", "keer", "spelningar", "تشغيل", "再生", "회 재생",
            "次播放", "बार चलाया", "diputar", "lượt nghe", "αναπαραγωγές",
        ],
        "tracks" => &[
            "tracks", "parça", "Titel", "titres", "canciones", "brani", "faixas",
            "треков", "треків", "utworów", "nummers", "låtar", "مقاطع", "曲", "곡",
            "首曲目", "ट्रैक", "lagu", "bài hát", "κομμάτια",
        ],
        "day" => &[
            "day", "gün", "Tag", "jour", "día", "giorno", "dia",
            "день", "день", "dzień", "dag", "dag", "يوم", "日", "일",
            "天", "दिन", "hari", "ngày", "ημέρα",
        ],
        "Top artists" => &[
            "Top artists", "En çok dinlenen sanatçılar", "Top-Künstler", "Top artistes", "Top artistas",
            "Artisti top", "Top artistas", "Топ исполнителей", "Топ виконавців", "Top artyści",
            "Topartiesten", "Toppartister", "أفضل الفنانين", "トップアーティスト", "인기 아티스트",
            "最常听的艺人", "शीर्ष कलाकार", "Artis teratas", "Nghệ sĩ hàng đầu", "Κορυφαίοι καλλιτέχνες",
        ],
        "Top tracks" => &[
            "Top tracks", "En çok dinlenen şarkılar", "Top-Titel", "Top titres", "Top canciones",
            "Brani top", "Top músicas", "Топ треков", "Топ треків", "Top utwory",
            "Topnummers", "Topplåtar", "أفضل الأغاني", "トップトラック", "인기 곡",
            "最常听的歌曲", "शीर्ष गाने", "Lagu teratas", "Bài hát hàng đầu", "Κορυφαία κομμάτια",
        ],
        "Listening rhythm (24h)" => &[
            "Listening rhythm (24h)", "Dinleme ritmi (24 saat)", "Hörrhythmus (24h)", "Rythme d’écoute (24h)",
            "Ritmo de escucha (24h)", "Ritmo di ascolto (24h)", "Ritmo de escuta (24h)", "Ритм прослушивания (24ч)",
            "Ритм прослуховування (24г)", "Rytm słuchania (24h)", "Luisterritme (24u)", "Lyssningsrytm (24h)",
            "إيقاع الاستماع (24 ساعة)", "時間帯別再生 (24時間)", "시간대별 청취 (24시간)", "24小时收听节奏",
            "सुनने की लय (24 घंटे)", "Ritme mendengarkan (24j)", "Nhịp nghe (24h)", "Ρυθμός ακρόασης (24ω)",
        ],
        "No listening data yet" => &[
            "No listening data yet", "Henüz dinleme verisi yok", "Noch keine Hördaten", "Aucune donnée d’écoute",
            "Sin datos de escucha", "Nessun dato di ascolto", "Sem dados de escuta", "Пока нет данных",
            "Поки немає даних", "Brak danych", "Nog geen luistergegevens", "Inga lyssningsdata ännu",
            "لا توجد بيانات استماع بعد", "再生データはまだありません", "아직 청취 기록이 없습니다", "暂无收听记录",
            "अभी कोई डेटा नहीं है", "Belum ada data", "Chưa có dữ liệu nghe", "Δεν υπάρχουν δεδομένα ακόμη",
        ],
        "Scrobbling settings" => &[
            "Scrobbling settings", "Scrobbling ayarları", "Scrobbling-Einstellungen", "Paramètres Scrobbling",
            "Ajustes de Scrobbling", "Impostazioni Scrobbling", "Configurações de Scrobbling", "Настройки скробблинга",
            "Налаштування скробблінгу", "Ustawienia Scrobblingu", "Scrobbling-instellingen", "Scrobbling-inställningar",
            "إعدادات Scrobbling", "スクロブル設定", "스크로블링 설정", "同步设置",
            "स्क्रोबलिंग सेटिंग्स", "Pengaturan Scrobbling", "Cài đặt Scrobbling", "Ρυθμίσεις Scrobbling",
        ],
        "Scrobbling (Last.fm & ListenBrainz)" => &[
            "Scrobbling (Last.fm & ListenBrainz)", "Scrobbling (Last.fm ve ListenBrainz)", "Scrobbling (Last.fm & ListenBrainz)",
            "Scrobbling (Last.fm & ListenBrainz)", "Scrobbling (Last.fm y ListenBrainz)", "Scrobbling (Last.fm e ListenBrainz)",
            "Scrobbling (Last.fm e ListenBrainz)", "Скробблинг (Last.fm и ListenBrainz)", "Скробблінг (Last.fm і ListenBrainz)",
            "Scrobbling (Last.fm i ListenBrainz)", "Scrobbling (Last.fm & ListenBrainz)", "Scrobbling (Last.fm & ListenBrainz)",
            "Scrobbling (Last.fm و ListenBrainz)", "スクロブル (Last.fm・ListenBrainz)", "스크로블링 (Last.fm & ListenBrainz)",
            "同步记录 (Last.fm 与 ListenBrainz)", "स्क्रोबलिंग (Last.fm और ListenBrainz)", "Scrobbling (Last.fm & ListenBrainz)",
            "Scrobbling (Last.fm & ListenBrainz)", "Scrobbling (Last.fm & ListenBrainz)",
        ],
        "Clean duplicates" => &[
            "Clean duplicates", "Tekrarları temizle", "Duplikate entfernen", "Supprimer les doublons",
            "Limpiar duplicados", "Rimuovi duplicati", "Limpar duplicatas", "Удалить дубликаты",
            "Видалити дублікати", "Usuń duplikaty", "Duplicaten verwijderen", "Rensa dubbletter",
            "إزالة المكررات", "重複を削除", "중복 제거", "清理重复曲目",
            "डुप्लिकेट हटाएं", "Hapus duplikat", "Xóa bài trùng", "Καθαρισμός διπλότυπων",
        ],
        "Cleaning duplicates" => &[
            "Cleaning duplicates", "Tekrarlar temizleniyor", "Entferne Duplikate", "Nettoyage des doublons",
            "Limpiando duplicados", "Rimozione duplicati", "Limpando duplicatas", "Удаление дубликатов",
            "Видалення дублікатів", "Usuwanie duplikatów", "Duplicaten verwijderen", "Rensar dubbletter",
            "جارٍ إزالة المكررات", "重複を削除中", "중복 제거 중", "正在清理重复曲目",
            "डुप्लिकेट हटा रहा है", "Menghapus duplikat", "Đang xóa bài trùng", "Καθαρισμός διπλότυπων",
        ],
        "0 duplicates" => &[
            "0 duplicates", "0 tekrar", "0 Duplikate", "0 doublon", "0 duplicados", "0 duplicati",
            "0 duplicatas", "0 дубликатов", "0 дублікатів", "0 duplikatów", "0 duplicaten", "0 dubbletter",
            "0 مكرر", "重複なし", "중복 없음", "无重复", "0 डुप्लिकेट", "0 duplikat", "0 trùng lặp", "0 διπλότυπα",
        ],
        "Export" => &[
            "Export", "Dışa aktar", "Exportieren", "Exporter", "Exportar", "Esporta", "Exportar",
            "Экспорт", "Експорт", "Eksportuj", "Exporteren", "Exportera", "تصدير", "エクスポート", "내보내기",
            "导出", "निर्यात", "Ekspor", "Xuất", "Εξαγωγή",
        ],
        "Restore" => &[
            "Restore", "Geri yükle", "Wiederherstellen", "Restaurer", "Restaurar", "Ripristina", "Restaurar",
            "Восстановить", "Відновити", "Przywróć", "Herstellen", "Återställ", "استعادة", "復元", "복원",
            "恢复", "पुनर्स्थापित करें", "Pulihkan", "Khôi phục", "Επαναφορά",
        ],
        "Restore backup" => &[
            "Restore backup", "Yedekten geri yükle", "Backup wiederherstellen", "Restaurer une sauvegarde",
            "Restaurar copia", "Ripristina backup", "Restaurar backup", "Восстановить бэкап",
            "Відновити копію", "Przywróć kopię", "Back-up herstellen", "Återställ säkerhetskopia",
            "استعادة نسخة", "バックアップを復元", "백업 복원", "从备份恢复",
            "बैकअप पुनर्स्थापित करें", "Pulihkan cadangan", "Khôi phục bản sao lưu", "Επαναφορά αντιγράφου",
        ],
        "Restoring playlist…" => &[
            "Restoring playlist…", "Çalma listesi geri yükleniyor…", "Playlist wird wiederhergestellt…",
            "Restauration de la playlist…", "Restaurando lista…", "Ripristino playlist…",
            "Restaurando playlist…", "Восстановление плейлиста…", "Відновлення плейлиста…",
            "Przywracanie playlisty…", "Afspeellijst herstellen…", "Återställer spellista…",
            "جارٍ استعادة قائمة التشغيل…", "プレイリストを復元中…", "재생목록 복원 중…", "正在恢复歌单…",
            "प्लेलिस्ट पुनर्स्थापित हो रही है…", "Memulihkan playlist…", "Đang khôi phục danh sách…", "Επαναφορά λίστας…",
        ],
        "Backups" => &[
            "Backups", "Yedekler", "Backups", "Sauvegardes", "Copias", "Backup", "Backups",
            "Бэкапы", "Резервні копії", "Kopie", "Back-ups", "Säkerhetskopior", "النسخ الاحتياطية",
            "バックアップ", "백업", "备份", "बैकअप", "Cadangan", "Bản sao lưu", "Αντίγραφα",
        ],
        "Playlist Backups" => &[
            "Playlist Backups", "Çalma Listesi Yedekleri", "Playlist-Backups", "Sauvegardes de playlists",
            "Copias de listas", "Backup playlist", "Backups de Playlists", "Резервные копии плейлистов",
            "Резервні копії плейлистів", "Kopie playlist", "Afspeellijst-back-ups", "Spellistebackuper",
            "نسخ قوائم التشغيل", "プレイリストバックアップ", "재생목록 백업", "歌单备份",
            "प्लेलिस्ट बैकअप", "Cadangan Playlist", "Sao lưu danh sách phát", "Αντίγραφα λιστών",
        ],
        "Backup all playlists" => &[
            "Backup all playlists", "Tüm listeleri yedekle", "Alle Playlists sichern", "Tout sauvegarder",
            "Respaldar todas", "Salva tutte le playlist", "Fazer backup de tudo", "Сохранить все плейлисты",
            "Зберегти всі плейлисти", "Zapisz wszystkie playlisty", "Alles back-uppen", "Säkerhetskopiera alla",
            "نسخ جميع القوائم", "全プレイリストを保存", "모든 재생목록 백업", "备份全部歌单",
            "सभी प्लेलिस्ट बैकअप करें", "Cadangkan semua playlist", "Sao lưu tất cả", "Αντίγραφο όλων των λιστών",
        ],
        "Saved accounts" => &[
            "Saved accounts", "Kayıtlı hesaplar", "Gespeicherte Konten", "Comptes enregistrés",
            "Cuentas guardadas", "Account salvati", "Contas salvas", "Сохранённые аккаунты",
            "Збережені акаунти", "Zapisane konta", "Opgeslagen accounts", "Sparade konton",
            "الحسابات المحفوظة", "保存済みアカウント", "저장된 계정", "已保存的账号",
            "सहेजे गए खाते", "Akun tersimpan", "Tài khoản đã lưu", "Αποθηκευμένοι λογαριασμοί",
        ],
        "Add account" => &[
            "Add account", "Hesap ekle", "Konto hinzufügen", "Ajouter un compte",
            "Añadir cuenta", "Aggiungi account", "Adicionar conta", "Добавить аккаунт",
            "Додати акаунт", "Dodaj konto", "Account toevoegen", "Lägg till konto",
            "إضافة حساب", "アカウントを追加", "계정 추가", "添加账号",
            "खाता जोड़ें", "Tambah akun", "Thêm tài khoản", "Προσθήκη λογαριασμού",
        ],
        "Switch" => &[
            "Switch", "Geçiş yap", "Wechseln", "Changer",
            "Cambiar", "Cambia", "Trocar", "Переключить",
            "Перемкнути", "Przełącz", "Wisselen", "Byt",
            "تبديل", "切替", "전환", "切换",
            "बदलें", "Ganti", "Chuyển", "Εναλλαγή",
        ],
        "Remove" => &[
            "Remove", "Kaldır", "Entfernen", "Supprimer",
            "Quitar", "Rimuovi", "Remover", "Удалить",
            "Видалити", "Usuń", "Verwijderen", "Ta bort",
            "إزالة", "削除", "제거", "移除",
            "हटाएँ", "Hapus", "Xóa", "Αφαίρεση",
        ],
        "Dual-language lyrics translation" => &[
            "Dual-language lyrics translation", "Çift dil şarkı sözü çevirisi", "Zweisprachige Songtext-Übersetzung", "Traduction bilingue des paroles",
            "Traducción bilingüe de letras", "Traduzione testi bilingue", "Tradução bilíngue de letras", "Двуязычный перевод текста",
            "Двомовний переклад тексту", "Dwujęzyczne tłumaczenie tekstu", "Tweetalige songtekstvertaling", "Tvåspråkig textöversättning",
            "ترجمة الكلمات بلغتين", "歌詞の2言語翻訳", "이중 언어 가사 번역", "双语歌词翻译",
            "द्विभाषी गीत अनुवाद", "Terjemahan lirik dwibahasa", "Dịch lời bài hát song ngữ", "Δίγλωσση μετάφραση στίχων",
        ],
        "Translate lyrics" => &[
            "Translate lyrics", "Şarkı sözlerini çevir", "Songtexte übersetzen", "Traduire les paroles",
            "Traducir letras", "Traduci testi", "Traduzir letras", "Переводить текст",
            "Перекладати текст", "Tłumacz tekst", "Songtekst vertalen", "Översätt texter",
            "ترجمة الكلمات", "歌詞を翻訳", "가사 번역", "翻译歌词",
            "बोल अनुवाद करें", "Terjemahkan lirik", "Dịch lời bài hát", "Μετάφραση στίχων",
        ],
        "Dual lyrics" => &[
            "Dual lyrics", "Çift dil söz", "Zweisprachig", "Paroles bilingues",
            "Letras bilingües", "Testo bilingue", "Letras bilíngues", "Двойной текст",
            "Двомовний текст", "Dwujęzyczne", "Tweetalig", "Tvåspråkig",
            "كلمات ثنائية", "2言語歌詞", "이중 가사", "双语歌词",
            "द्विभाषी बोल", "Lirik ganda", "Lời song ngữ", "Δίγλωσσοι στίχοι",
        ],
        "Translating" => &[
            "Translating", "Çevriliyor", "Übersetze", "Traduction",
            "Traduciendo", "Traduzione", "Traduzindo", "Перевод",
            "Переклад", "Tłumaczenie", "Vertalen", "Översätter",
            "جارٍ الترجمة", "翻訳中", "번역 중", "正在翻译",
            "अनुवाद हो रहा है", "Menerjemahkan", "Đang dịch", "Μετάφραση",
        ],
        "Show romanization (Romaji / Pinyin / Cyrillic)" => &[
            "Show romanization (Romaji / Pinyin / Cyrillic)", "Okunuş göster (Romaji / Pinyin / Kiril)",
            "Romanisierung anzeigen (Romaji / Pinyin / Kyrillisch)", "Afficher la romanisation (Romaji / Pinyin / Cyrillique)",
            "Mostrar romanización (Romaji / Pinyin / Cirílico)", "Mostra romanizzazione (Romaji / Pinyin / Cirillico)",
            "Mostrar romanização (Romaji / Pinyin / Cirílico)", "Показывать романизацию (Ромадзи / Пиньинь)",
            "Показувати романізацію (Ромадзі / Піньїнь)", "Pokaż romanizację (Romaji / Pinyin)",
            "Romanisatie tonen (Romaji / Pinyin)", "Visa romanisering (Romaji / Pinyin)",
            "إظهار النطق اللاتيني (Romaji / Pinyin)", "ローマ字・ピンインを表示",
            "로마자 발음 표시 (Romaji / Pinyin)", "显示罗马音 / 拼音",
            "रोमन उच्चारण दिखाएं (Romaji / Pinyin)", "Tampilkan romanisasi (Romaji / Pinyin)",
            "Hiện phiên âm Latinh (Romaji / Pinyin)", "Εμφάνιση μεταγραφής (Romaji / Pinyin)",
        ],
        "Translation language" => &[
            "Translation language", "Çeviri dili", "Übersetzungssprache", "Langue de traduction",
            "Idioma de traducción", "Lingua di traduzione", "Idioma de tradução", "Язык перевода",
            "Мова перекладу", "Język tłumaczenia", "Vertaaltaal", "Översättningsspråk",
            "لغة الترجمة", "翻訳先の言語", "번역 언어", "翻译目标语言",
            "अनुवाद भाषा", "Bahasa terjemahan", "Ngôn ngữ dịch", "Γλώσσα μετάφρασης",
        ],
        "OBS / Stream Overlay" => &[
            "OBS / Stream Overlay", "OBS / Yayın Katmanı", "OBS / Stream-Overlay", "OBS / Overlay de stream",
            "OBS / Overlay de transmisión", "OBS / Overlay streaming", "OBS / Overlay de live", "OBS / Оверлей для стрима",
            "OBS / Оверлей для стріму", "OBS / Nakładka stream", "OBS / Stream-overlay", "OBS / Stream-överlägg",
            "طبقة البث OBS", "OBS / 配信オーバーレイ", "OBS / 방송 오버레이", "OBS / 直播歌词浮层",
            "OBS / स्ट्रीम ओवरले", "OBS / Overlay Stream", "OBS / Lớp phủ stream", "OBS / Επικάλυψη ροής",
        ],
        "Enable OBS overlay" => &[
            "Enable OBS overlay", "OBS katmanını aç", "OBS-Overlay aktivieren", "Activer l’overlay OBS",
            "Activar overlay OBS", "Attiva overlay OBS", "Ativar overlay OBS", "Включить OBS-оверлей",
            "Увімкнути OBS-оверлей", "Włącz nakładkę OBS", "OBS-overlay inschakelen", "Aktivera OBS-överlägg",
            "تفعيل طبقة OBS", "OBS オーバーレイを有効化", "OBS 오버레이 켜기", "启用 OBS 直播浮层",
            "OBS ओवरले चालू करें", "Aktifkan overlay OBS", "Bật lớp phủ OBS", "Ενεργοποίηση OBS overlay",
        ],
        "Overlay port" => &[
            "Overlay port", "Katman portu", "Overlay-Port", "Port de l’overlay",
            "Puerto del overlay", "Porta overlay", "Porta do overlay", "Порт оверлея",
            "Порт оверлею", "Port nakładki", "Overlay-poort", "Överläggsport",
            "منفذ الطبقة", "オーバーレイポート", "오버레이 포트", "本地端口",
            "ओवरले पोर्ट", "Port overlay", "Cổng lớp phủ", "Θύρα overlay",
        ],
        "Overlay style" => &[
            "Overlay style", "Katman stili", "Overlay-Stil", "Style d’overlay",
            "Estilo de overlay", "Stile overlay", "Estilo do overlay", "Стиль оверлея",
            "Стиль оверлею", "Styl nakładki", "Overlay-stijl", "Överläggsstil",
            "نمط الطبقة", "オーバーレイスタイル", "오버레이 스타일", "浮层样式",
            "ओवरले शैली", "Gaya overlay", "Kiểu lớp phủ", "Στυλ overlay",
        ],
        "Copy OBS URL" => &[
            "Copy OBS URL", "OBS URL'sini kopyala", "OBS-URL kopieren", "Copier l’URL OBS",
            "Copiar URL de OBS", "Copia URL OBS", "Copiar URL do OBS", "Копировать URL OBS",
            "Копіювати URL OBS", "Kopiuj adres OBS", "OBS-URL kopiëren", "Kopiera OBS-URL",
            "نسخ رابط OBS", "OBS URL をコピー", "OBS URL 복사", "复制 OBS 地址",
            "OBS URL कॉपी करें", "Salin URL OBS", "Sao chép URL OBS", "Αντιγραφή OBS URL",
        ],
        "Open overlay preview" => &[
            "Open overlay preview", "Katman önizlemesini aç", "Overlay-Vorschau öffnen", "Ouvrir l’aperçu",
            "Abrir vista previa", "Apri anteprima overlay", "Abrir prévia", "Открыть предпросмотр",
            "Відкрити перегляд", "Otwórz podgląd", "Voorbeeld openen", "Öppna förhandsvisning",
            "فتح المعاينة", "プレビューを開く", "미리보기 열기", "打开浏览器预览",
            "प्रीव्यू खोलें", "Buka pratinjau", "Mở xem trước", "Άνοιγμα προεπισκόπησης",
        ],
        "Filter languages…" => &[
            "Filter languages…", "Dil ara…", "Sprachen filtern…", "Filtrer les langues…",
            "Filtrar idiomas…", "Filtra lingue…", "Filtrar idiomas…", "Поиск языка…",
            "Пошук мови…", "Szukaj języka…", "Talen filteren…", "Filtrera språk…",
            "ابحث عن لغة…", "言語を検索…", "언어 검색…", "搜索语言…",
            "भाषा खोजें…", "Cari bahasa…", "Tìm ngôn ngữ…", "Αναζήτηση γλώσσας…",
        ],
        "FPS Limit" => &[
            "FPS Limit", "FPS Sınırı", "FPS-Limit", "Limite FPS",
            "Límite FPS", "Limite FPS", "Limite FPS", "Лимит FPS",
            "Ліміт FPS", "Limit FPS", "FPS-limiet", "FPS-gräns",
            "حد الإطارات", "FPS 上限", "FPS 제한", "帧率上限",
            "FPS सीमा", "Batas FPS", "Giới hạn FPS", "Όριο FPS",
        ],
        "Unlimited" => &[
            "Unlimited", "Sınırsız", "Unbegrenzt", "Illimité",
            "Ilimitado", "Illimitato", "Ilimitado", "Без лимита",
            "Без ліміту", "Bez limitu", "Onbeperkt", "Obegränsad",
            "غير محدود", "無制限", "무제한", "无限制",
            "असीमित", "Tanpa batas", "Không giới hạn", "Απεριόριστο",
        ],
        "Auto Game Mode (Eco 30 FPS in fullscreen)" => &[
            "Auto Game Mode (Eco 30 FPS in fullscreen)", "Otomatik Oyun Modu (Tam ekranda 30 FPS)",
            "Auto-Spielmodus (30 FPS im Vollbild)", "Mode Jeu auto (30 FPS plein écran)",
            "Modo Juego auto (30 FPS en pantalla completa)", "Modalità Gioco auto (30 FPS)",
            "Modo Jogo auto (30 FPS em tela cheia)", "Авто-игровой режим (30 FPS)",
            "Авто-ігровий режим (30 FPS)", "Auto tryb gry (30 FPS)",
            "Auto gamemodus (30 FPS)", "Auto spelläge (30 FPS)",
            "وضع اللعب التلقائي (30 FPS)", "自動ゲームモード (30 FPS)",
            "자동 게임 모드 (30 FPS)", "自动游戏模式 (全屏 30 FPS)",
            "ऑटो गेम मोड (30 FPS)", "Mode Game Otomatis (30 FPS)",
            "Chế độ Game tự động (30 FPS)", "Αυτόματη λειτουργία παιχνιδιού (30 FPS)",
        ],
        "AutoEQ headphone profiles" => &[
            "AutoEQ headphone profiles", "AutoEQ kulaklık profilleri",
            "AutoEQ-Kopfhörerprofile", "Profils casque AutoEQ",
            "Perfiles AutoEQ para auriculares", "Profili cuffie AutoEQ",
            "Perfis AutoEQ para fones", "Профили наушников AutoEQ",
            "Профілі навушників AutoEQ", "Profile słuchawek AutoEQ",
            "AutoEQ-koptelefoonprofielen", "AutoEQ-hörlursprofiler",
            "ملفات سماعات AutoEQ", "AutoEQ ヘッドホンプロファイル",
            "AutoEQ 헤드폰 프로필", "AutoEQ 耳机预设",
            "AutoEQ हेडफ़ोन प्रोफ़ाइल", "Profil headphone AutoEQ",
            "Cấu hình tai nghe AutoEQ", "Προφίλ ακουστικών AutoEQ",
        ],
        "Crossfade" => &[
            "Crossfade", "Çapraz geçiş", "Überblenden", "Fondu enchaîné",
            "Fundido cruzado", "Dissolvenza incrociata", "Crossfade", "Кроссфейд",
            "Кросфейд", "Przenikanie", "Crossfade", "Övertoning",
            "تداخل الصوت", "クロスフェード", "크로스페이드", "交叉淡入淡出",
            "क्रॉसफ़ेड", "Crossfade", "Chuyển mượt", "Ομαλή μετάβαση",
        ],
        "Gapless playback" => &[
            "Gapless playback", "Kesintisiz oynatma", "Lückenlose Wiedergabe", "Lecture continue",
            "Reproducción sin pausas", "Riproduzione senza interruzioni", "Reprodução contínua", "Без пауз между треками",
            "Без пауз між треками", "Odtwarzanie bez przerw", "Naadloos afspelen", "Uppspelning utan paus",
            "تشغيل بدون فواصل", "ギャップレス再生", "끊김 없는 재생", "无缝播放",
            "निरंतर प्लेबैक", "Putar tanpa jeda", "Phát liên tục", "Αδιάλειπτη αναπαραγωγή",
        ],
        "Loudness normalization (EBU R128)" => &[
            "Loudness normalization (EBU R128)", "Ses seviyesi eşitleme (EBU R128)",
            "Lautheitsnormalisierung (EBU R128)", "Normalisation du volume (EBU R128)",
            "Normalización de volumen (EBU R128)", "Normalizzazione volume (EBU R128)",
            "Normalização de volume (EBU R128)", "Нормализация громкости (EBU R128)",
            "Нормалізація гучності (EBU R128)", "Normalizacja głośności (EBU R128)",
            "Volumenormalisatie (EBU R128)", "Volymnormalisering (EBU R128)",
            "معادلة مستوى الصوت (EBU R128)", "音量ノーマライズ (EBU R128)",
            "음량 정규화 (EBU R128)", "响度标准化 (EBU R128)",
            "ध्वनि सामान्यीकरण (EBU R128)", "Normalisasi volume (EBU R128)",
            "Chuẩn hóa âm lượng (EBU R128)", "Κανονικοποίηση έντασης (EBU R128)",
        ],
        "Target loudness" => &[
            "Target loudness", "Hedef ses seviyesi", "Ziellautstärke", "Volume cible",
            "Volumen objetivo", "Volume target", "Volume alvo", "Целевая громкость",
            "Цільова гучність", "Docelowa głośność", "Doelvolume", "Målvolym",
            "مستوى الصوت المستهدف", "目標音量", "목표 음량", "目标响度",
            "लक्षित ध्वनि", "Target volume", "Âm lượng mục tiêu", "Στόχος έντασης",
        ],
        "Quiet (-16)" => &[
            "Quiet (-16)", "Kısık (-16)", "Leise (-16)", "Calme (-16)",
            "Suave (-16)", "Basso (-16)", "Suave (-16)", "Тихо (-16)",
            "Тихо (-16)", "Cicho (-16)", "Stil (-16)", "Tyst (-16)",
            "هادئ (-16)", "静か (-16)", "조용함 (-16)", "柔和 (-16)",
            "धीमा (-16)", "Pelan (-16)", "Nhẹ (-16)", "Χαμηλό (-16)",
        ],
        "Normal (-14)" => &[
            "Normal (-14)", "Normal (-14)", "Normal (-14)", "Normal (-14)",
            "Normal (-14)", "Normale (-14)", "Normal (-14)", "Норма (-14)",
            "Норма (-14)", "Normalny (-14)", "Normaal (-14)", "Normal (-14)",
            "عادي (-14)", "標準 (-14)", "보통 (-14)", "标准 (-14)",
            "सामान्य (-14)", "Normal (-14)", "Bình thường (-14)", "Κανονικό (-14)",
        ],
        "Loud (-11)" => &[
            "Loud (-11)", "Yüksek (-11)", "Laut (-11)", "Fort (-11)",
            "Alto (-11)", "Forte (-11)", "Alto (-11)", "Громко (-11)",
            "Гучно (-11)", "Głośno (-11)", "Luid (-11)", "Hög (-11)",
            "عالٍ (-11)", "大きめ (-11)", "크게 (-11)", "响亮 (-11)",
            "तेज़ (-11)", "Keras (-11)", "Lớn (-11)", "Δυνατό (-11)",
        ],
        "Sleep timer action" => &[
            "Sleep timer action", "Uyku zamanlayıcısı eylemi", "Sleep-Timer-Aktion", "Action minuterie",
            "Acción del temporizador", "Azione timer", "Ação do timer", "Действие таймера сна",
            "Дія таймера сну", "Akcja timera snu", "Slaaptimeractie", "Sovtimer-åtgärd",
            "إجراء مؤقت النوم", "スリープタイマー動作", "취침 타이머 동작", "睡眠定时动作",
            "स्लीप टाइमर क्रिया", "Aksi pengatur waktu", "Hành động hẹn giờ", "Ενέργεια χρονοδιακόπτη",
        ],
        "Fade out" => &[
            "Fade out", "Yavaşça kıs", "Ausblenden", "Fondu",
            "Desvanecer", "Sfuma", "Suavizar", "Затухание",
            "Згасання", "Wyciszanie", "Uitfaden", "Tona ut",
            "تلاشي", "フェードアウト", "페이드 아웃", "渐弱",
            "फ़ेड आउट", "Pudar keluar", "Giảm dần", "Σταδιακή μείωση",
        ],
        "Close app" => &[
            "Close app", "Kapat", "Schließen", "Fermer",
            "Cerrar app", "Chiudi app", "Fechar app", "Закрыть",
            "Закрити", "Zamknij", "Sluiten", "Stäng",
            "إغلاق", "終了", "앱 종료", "关闭应用",
            "ऐप बंद करें", "Tutup app", "Đóng ứng dụng", "Κλείσιμο",
        ],
        "Sleep PC" => &[
            "Sleep PC", "Bilgisayarı uyut", "PC in Ruhezustand", "Veille PC",
            "Suspender PC", "Sospendi PC", "Suspender PC", "Спящий режим",
            "Сплячий режим", "Uśpij PC", "Slaapstand", "Viloläge",
            "وضع السكون", "PC スリープ", "PC 절전", "休眠电脑",
            "PC स्लीप", "Tidurkan PC", "Ngủ máy tính", "Αναστολή PC",
        ],
        "Custom" => &[
            "Custom", "Özel", "Benutzerdefiniert", "Personnalisé",
            "Personalizado", "Personalizzato", "Personalizado", "Свой",
            "Власний", "Własny", "Aangepast", "Anpassad",
            "مخصص", "カスタム", "사용자 지정", "自定义",
            "कस्टम", "Kustom", "Tùy chỉnh", "Προσαρμοσμένο",
        ],
        "Save as preset" => &[
            "Save as preset", "Ön ayar kaydet", "Als Preset speichern", "Enregistrer",
            "Guardar preset", "Salva preset", "Salvar preset", "Сохранить пресет",
            "Зберегти пресет", "Zapisz preset", "Opslaan als preset", "Spara preset",
            "حفظ كإعداد", "プリセット保存", "프리셋 저장", "存为预设",
            "प्रीसेट सहेजें", "Simpan preset", "Lưu cấu hình", "Αποθήκευση προρύθμισης",
        ],
        "Auto preamp" => &[
            "Auto preamp", "Oto preamp", "Auto-Preamp", "Préampli auto",
            "Preamp auto", "Preamp auto", "Pré-amp auto", "Авто-преамп",
            "Авто-преамп", "Auto preamp", "Auto preamp", "Auto preamp",
            "تضخيم تلقائي", "自動プリアンプ", "자동 프리앰프", "自动前级",
            "ऑटो प्रीएम्प", "Preamp otomatis", "Tiền khuếch đại tự động", "Αυτόματη προενίσχυση",
        ],
        "Limiter on" => &[
            "Limiter on", "Sınırlayıcı açık", "Limiter an", "Limiteur actif",
            "Limitador activo", "Limiter attivo", "Limitador ativo", "Лимитер вкл",
            "Лімітер увімк", "Limiter wł.", "Limiter aan", "Limiter på",
            "المحدد نشط", "リミッター有効", "리미터 켜짐", "限幅器开启",
            "लिमिटर चालू", "Limiter aktif", "Bộ giới hạn bật", "Περιοριστής ενεργός",
        ],
        "Bypassed" => &[
            "Bypassed", "Devre dışı", "Bypass", "Contourné",
            "Omitido", "Bypassato", "Desativado", "Обход",
            "Обхід", "Pominięto", "Omzeild", "Förbikopplad",
            "متجاوز", "バイパス", "바이패스", "已旁路",
            "बायपास", "Bypass", "Bỏ qua", "Παράκαμψη",
        ],
        "Effect" => &[
            "Effect", "Efekt", "Effekt", "Effet",
            "Efecto", "Effetto", "Efeito", "Эффект",
            "Ефект", "Efekt", "Effect", "Effekt",
            "مؤثر", "エフェクト", "이펙트", "音效",
            "प्रभाव", "Efek", "Hiệu ứng", "Εφέ",
        ],
        "Optional sound effect" => &[
            "Optional sound effect", "İsteğe bağlı ses efekti", "Optionaler Klangeffekt", "Effet sonore optionnel",
            "Efecto de sonido opcional", "Effetto sonoro opzionale", "Efeito sonoro opcional", "Доп. звуковой эффект",
            "Додатковий звуковий ефект", "Opcjonalny efekt dźwiękowy", "Optioneel geluidseffect", "Valfri ljudeffekt",
            "مؤثر صوتي اختياري", "任意のサウンド効果", "선택형 음향 효과", "可选音效",
            "वैकल्पिक ध्वनि प्रभाव", "Efek suara opsional", "Hiệu ứng âm thanh tùy chọn", "Προαιρετικό ηχητικό εφέ",
        ],
        "Private Session" => &[
            "Private Session", "Gizli Oturum", "Private Sitzung", "Session privée",
            "Sesión privada", "Sessione privata", "Sessão privada", "Приватный режим",
            "Приватний режим", "Sesja prywatna", "Privésessie", "Privat session",
            "جلسة خاصة", "プライベートセッション", "비공개 세션", "私密会话",
            "निजी सत्र", "Sesi Pribadi", "Phiên riêng tư", "Ιδιωτική συνεδρία",
        ],
        "Energy Curve" => &[
            "Energy Curve", "Enerji Eğrisi", "Energiekurve", "Courbe d’énergie",
            "Curva de energía", "Curva energetica", "Curva de energia", "Кривая энергии",
            "Крива енергії", "Krzywa energii", "Energiecurve", "Energikurva",
            "منحنى الطاقة", "エネルギーカーブ", "에너지 커브", "能量曲线",
            "ऊर्जा वक्र", "Kurva Energi", "Đường cong năng lượng", "Καμπύλη ενέργειας",
        ],
        "System Tray & Global Hotkeys" => &[
            "System Tray & Global Hotkeys", "Sistem Tepsisi ve Global Kısayollar", "Systemtray & Globale Hotkeys", "Barre système et raccourcis globaux",
            "Bandeja del sistema y atajos globales", "Area di notifica e tasti rapidi globali", "Bandeja do sistema e atalhos globais", "Системный трей и глобальные клавиши",
            "Системний трей і глобальні клавіші", "Zasobnik systemowy i skróty globalne", "Systeemvak en globale sneltoetsen", "Systemfält och globala kortkommandon",
            "شريط النظام والاختصارات العامة", "システムトレイとグローバルホットキー", "시스템 트레이 및 전역 단축키", "系统托盘与全局快捷键",
            "सिस्टम ट्रे और ग्लोबल हॉटकी", "System Tray & Hotkey Global", "Khay hệ thống & phím tắt toàn cục", "Περιοχή ειδοποιήσεων & καθολικά πλήκτρα",
        ],
        "Minimize to tray on close" => &[
            "Minimize to tray on close", "Kapatınca tepsiye küçült", "Beim Schließen in Tray minimieren", "Réduire dans la barre à la fermeture",
            "Minimizar a la bandeja al cerrar", "Riduci nell'area di notifica alla chiusura", "Minimizar para a bandeja ao fechar", "Сворачивать в трей при закрытии",
            "Згортати в трей при закритті", "Minimalizuj do zasobnika przy zamykaniu", "Minimaliseren naar systeemvak bij sluiten", "Minimera till fältet vid stängning",
            "تصغير إلى الشريط عند الإغلاق", "閉じる時にトレイへ最小化", "닫을 때 트레이로 최소화", "关闭时最小化到托盘",
            "बंद करने पर ट्रे में छोटा करें", "Minimalkan ke tray saat ditutup", "Thu nhỏ vào khay khi đóng", "Ελαχιστοποίηση στην περιοχή ειδοποιήσεων",
        ],
        "Minimize to tray" => &[
            "Minimize to tray", "Tepsiye küçült", "In Tray minimieren", "Réduire dans la barre",
            "Minimizar a la bandeja", "Riduci nell'area di notifica", "Minimizar para a bandeja", "Свернуть в трей",
            "Згорнути в трей", "Minimalizuj do zasobnika", "Minimaliseren naar systeemvak", "Minimera till fältet",
            "تصغير إلى الشريط", "トレイに最小化", "트레이로 최소화", "最小化到托盘",
            "ट्रे में छोटा करें", "Minimalkan ke tray", "Thu nhỏ vào khay", "Ελαχιστοποίηση στο tray",
        ],
        "Enable global hotkeys" => &[
            "Enable global hotkeys", "Global kısayolları etkinleştir", "Globale Hotkeys aktivieren", "Activer les raccourcis globaux",
            "Activar atajos globales", "Attiva tasti rapidi globali", "Ativar atalhos globais", "Включить глобальные клавиши",
            "Увімкнути глобальні клавіші", "Włącz skróty globalne", "Globale sneltoetsen inschakelen", "Aktivera globala kortkommandon",
            "تفعيل الاختصارات العامة", "グローバルホットキーを有効にする", "전역 단축키 사용", "启用全局快捷键",
            "ग्लोबल हॉटकी सक्षम करें", "Aktifkan hotkey global", "Bật phím tắt toàn cục", "Ενεργοποίηση καθολικών πλήκτρων",
        ],
        "Apply hotkeys" => &[
            "Apply hotkeys", "Kısayolları uygula", "Hotkeys anwenden", "Appliquer les raccourcis",
            "Aplicar atajos", "Applica tasti rapidi", "Aplicar atalhos", "Применить клавиши",
            "Застосувати клавіші", "Zastosuj skróty", "Sneltoetsen toepassen", "Använd kortkommandon",
            "تطبيق الاختصارات", "ホットキーを適用", "단축키 적용", "应用快捷键",
            "हॉटकी लागू करें", "Terapkan hotkey", "Áp dụng phím tắt", "Εφαρμογή πλήκτρων",
        ],
        "Reset defaults" => &[
            "Reset defaults", "Varsayılanlara sıfırla", "Standard wiederherstellen", "Réinitialiser",
            "Restablecer", "Ripristina predefiniti", "Redefinir padrões", "Сбросить по умолчанию",
            "Скинути за замовчуванням", "Przywróć domyślne", "Standaard herstellen", "Återställ standard",
            "إعادة الضبط", "デフォルトに戻す", "기본값 재설정", "恢复默认",
            "डिफ़ॉल्ट रीसेट करें", "Reset default", "Đặt lại mặc định", "Επαναφορά προεπιλογών",
        ],
        "Listen Together" => &[
            "Listen Together", "Birlikte Dinle", "Gemeinsam hören", "Écouter ensemble",
            "Escuchar juntos", "Ascolta insieme", "Ouvir juntos", "Слушать вместе",
            "Слухати разом", "Słuchaj razem", "Samen luisteren", "Lyssna tillsammans",
            "الاستماع معًا", "一緒に聴く", "함께 듣기", "一起听",
            "साथ में सुनें", "Dengar Bersama", "Nghe cùng nhau", "Ακρόαση μαζί",
        ],
        "Display name" => &[
            "Display name", "Görünen ad", "Anzeigename", "Nom d'affichage",
            "Nombre visible", "Nome visualizzato", "Nome de exibição", "Отображаемое имя",
            "Ім'я для показу", "Nazwa wyświetlana", "Weergavenaam", "Visningsnamn",
            "الاسم المعروض", "表示名", "표시 이름", "显示名称",
            "प्रदर्शन नाम", "Nama tampilan", "Tên hiển thị", "Εμφανιζόμενο όνομα",
        ],
        "Room port" => &[
            "Room port", "Oda portu", "Raum-Port", "Port du salon",
            "Puerto de sala", "Porta stanza", "Porta da sala", "Порт комнаты",
            "Порт кімнати", "Port pokoju", "Kamerpoort", "Rumsport",
            "منفذ الغرفة", "ルームポート", "방 포트", "房间端口",
            "रूम पोर्ट", "Port ruang", "Cổng phòng", "Θύρα δωματίου",
        ],
        "Host room" => &[
            "Host room", "Oda kur", "Raum hosten", "Créer un salon",
            "Crear sala", "Crea stanza", "Criar sala", "Создать комнату",
            "Створити кімнату", "Utwórz pokój", "Kamer hosten", "Skapa rum",
            "إنشاء غرفة", "ルームを作成", "방 만들기", "创建房间",
            "रूम बनाएं", "Buat ruang", "Tạo phòng", "Δημιουργία δωματίου",
        ],
        "Join room" => &[
            "Join room", "Odaya katıl", "Raum beitreten", "Rejoindre un salon",
            "Unirse a sala", "Entra nella stanza", "Entrar na sala", "Войти в комнату",
            "Приєднатися до кімнати", "Dołącz do pokoju", "Deelnemen aan kamer", "Gå med i rum",
            "انضمام إلى غرفة", "ルームに参加", "방 참가", "加入房间",
            "रूम में जुड़ें", "Gabung ruang", "Tham gia phòng", "Συμμετοχή σε δωμάτιο",
        ],
        "Leave room" => &[
            "Leave room", "Odadan ayrıl", "Raum verlassen", "Quitter le salon",
            "Salir de sala", "Esci dalla stanza", "Sair da sala", "Покинуть комнату",
            "Покинути кімнату", "Opuść pokój", "Kamer verlaten", "Lämna rum",
            "مغادرة الغرفة", "ルームを退出", "방 나가기", "离开房间",
            "रूम छोड़ें", "Keluar ruang", "Rời phòng", "Αποχώρηση από δωμάτιο",
        ],
        "Copy invite link" => &[
            "Copy invite link", "Davet linkini kopyala", "Einladungslink kopieren", "Copier le lien d'invitation",
            "Copiar enlace de invitación", "Copia link di invito", "Copiar link de convite", "Копировать ссылку",
            "Копіювати посилання", "Kopiuj link zaproszenia", "Uitnodigingslink kopiëren", "Kopiera inbjudningslänk",
            "نسخ رابط الدعوة", "招待リンクをコピー", "초대 링크 복사", "复制邀请链接",
            "आमंत्रण लिंक कॉपी करें", "Salin tautan undangan", "Sao chép liên kết mời", "Αντιγραφή συνδέσμου",
        ],
        "Room code" => &[
            "Room code", "Oda kodu", "Raumcode", "Code du salon",
            "Código de sala", "Codice stanza", "Código da sala", "Код комнаты",
            "Код кімнати", "Kod pokoju", "Kamercode", "Rumskod",
            "رمز الغرفة", "ルームコード", "방 코드", "房间代码",
            "रूम कोड", "Kode ruang", "Mã phòng", "Κωδικός δωματίου",
        ],
        "Room link or host:port" => &[
            "Room link or host:port", "Oda linki veya host:port", "Raumlink oder host:port", "Lien du salon ou host:port",
            "Enlace o host:port", "Link stanza o host:port", "Link ou host:port", "Ссылка или host:port",
            "Посилання або host:port", "Link pokoju lub host:port", "Kamerlink of host:port", "Rumslänk eller host:port",
            "رابط الغرفة أو host:port", "ルームリンクまたはhost:port", "방 링크 또는 host:port", "房间链接或 host:port",
            "रूम लिंक या host:port", "Tautan ruang atau host:port", "Liên kết hoặc host:port", "Σύνδεσμος ή host:port",
        ],
        "Peers" => &[
            "Peers", "Katılımcılar", "Teilnehmer", "Participants",
            "Participantes", "Partecipanti", "Participantes", "Участники",
            "Учасники", "Uczestnicy", "Deelnemers", "Deltagare",
            "المشاركون", "参加者", "참가자", "参与者",
            "प्रतिभागी", "Peserta", "Người tham gia", "Συμμετέχοντες",
        ],
        "Chat message" => &[
            "Chat message", "Sohbet mesajı", "Chatnachricht", "Message",
            "Mensaje", "Messaggio", "Mensagem", "Сообщение",
            "Повідомлення", "Wiadomość", "Chatbericht", "Chattmeddelande",
            "رسالة دردشة", "チャットメッセージ", "채팅 메시지", "聊天消息",
            "चैट संदेश", "Pesan obrolan", "Tin nhắn", "Μήνυμα συνομιλίας",
        ],
        "Send" => &[
            "Send", "Gönder", "Senden", "Envoyer",
            "Enviar", "Invia", "Enviar", "Отправить",
            "Надіслати", "Wyślij", "Verzenden", "Skicka",
            "إرسال", "送信", "보내기", "发送",
            "भेजें", "Kirim", "Gửi", "Αποστολή",
        ],
        "Volume up" => &[
            "Volume up", "Sesi artır", "Lauter", "Monter le volume",
            "Subir volumen", "Alza volume", "Aumentar volume", "Громче",
            "Гучніше", "Głośniej", "Volume omhoog", "Höj volymen",
            "رفع الصوت", "音量を上げる", "볼륨 올리기", "增大音量",
            "आवाज़ बढ़ाएं", "Naikkan volume", "Tăng âm lượng", "Αύξηση έντασης",
        ],
        "Volume down" => &[
            "Volume down", "Sesi azalt", "Leiser", "Baisser le volume",
            "Bajar volumen", "Abbassa volume", "Diminuir volume", "Тише",
            "Тихіше", "Ciszej", "Volume omlaag", "Sänk volymen",
            "خفض الصوت", "音量を下げる", "볼륨 내리기", "减小音量",
            "आवाज़ घटाएं", "Turunkan volume", "Giảm âm lượng", "Μείωση έντασης",
        ],
        "Mute / Unmute" => &[
            "Mute / Unmute", "Sesi kapat / aç", "Stumm / Ton an", "Muet / Son",
            "Silenciar / Activar", "Muto / Attiva", "Silenciar / Ativar", "Выкл / Вкл звук",
            "Вимк / Увімк звук", "Wycisz / Włącz", "Dempen / Dempen opheffen", "Tysta / Slå på",
            "كتم / تشغيل الصوت", "ミュート / 解除", "음소거 / 해제", "静音 / 取消静音",
            "म्यूट / अनम्यूट", "Bisukan / Bunyikan", "Tắt / Bật tiếng", "Σίγαση / Επαναφορά",
        ],
        "Like / Unlike track" => &[
            "Like / Unlike track", "Şarkıyı beğen / kaldır", "Titel liken / entfernen", "Aimer / Ne plus aimer",
            "Me gusta / Quitar", "Mi piace / Rimuovi", "Curtir / Descurtir", "Лайк / Убрать лайк",
            "Лайк / Прибрати", "Lubię / Usuń", "Leuk / Niet leuk", "Gilla / Ogilla",
            "إعجاب / إلغاء", "いいね / 解除", "좋아요 / 취소", "喜欢 / 取消喜欢",
            "लाइक / अनलाइक", "Suka / Batal suka", "Thích / Bỏ thích", "Μου αρέσει / Αφαίρεση",
        ],
        "Show / Hide Spotirs" => &[
            "Show / Hide Spotirs", "Spotirs'ı göster / gizle", "Spotirs zeigen / verstecken", "Afficher / Masquer Spotirs",
            "Mostrar / Ocultar Spotirs", "Mostra / Nascondi Spotirs", "Mostrar / Ocultar Spotirs", "Показать / Скрыть Spotirs",
            "Показати / Сховати Spotirs", "Pokaż / Ukryj Spotirs", "Spotirs tonen / verbergen", "Visa / Dölj Spotirs",
            "إظهار / إخفاء Spotirs", "Spotirsを表示 / 非表示", "Spotirs 표시 / 숨기기", "显示 / 隐藏 Spotirs",
            "Spotirs दिखाएं / छिपाएं", "Tampilkan / Sembunyikan Spotirs", "Hiện / Ẩn Spotirs", "Εμφάνιση / Απόκρυψη Spotirs",
        ],
        "App Icon" => &[
            "App Icon", "Uygulama Simgesi", "App-Symbol", "Icône de l'application",
            "Icono de la app", "Icona app", "Ícone do app", "Значок приложения",
            "Значок програми", "Ikona aplikacji", "App-pictogram", "Appikon",
            "أيقونة التطبيق", "アプリアイコン", "앱 아이콘", "应用图标",
            "ऐप आइकन", "Ikon Aplikasi", "Biểu tượng ứng dụng", "Εικονίδιο εφαρμογής",
        ],
        "Taskbar & tray preview" => &[
            "Taskbar & tray preview", "Görev çubuğu ve tepsi önizlemesi", "Taskleisten- & Tray-Vorschau", "Aperçu barre des tâches",
            "Vista previa en barra", "Anteprima barra delle applicazioni", "Prévia na barra e bandeja", "Предпросмотр в трее",
            "Попередній перегляд у треї", "Podgląd w zasobniku", "Taakbalk- & systeemvakvoorbeeld", "Förhandsvisning",
            "معاينة شريط المهام", "タスクバーとトレイのプレビュー", "작업 표시줄 및 트레이 미리보기", "任务栏和托盘预览",
            "टास्कबार और ट्रे पूर्वावलोकन", "Pratinjau taskbar & tray", "Xem trước thanh tác vụ", "Προεπισκόπηση γραμμής",
        ],
        "Show when paused" => &[
            "Show when paused", "Duraklatıldığında göster", "Bei Pause anzeigen", "Afficher en pause",
            "Mostrar en pausa", "Mostra in pausa", "Mostrar quando pausado", "Показывать на паузе",
            "Показувати на паузі", "Pokaż przy pauzie", "Tonen bij pauze", "Visa vid paus",
            "إظهار عند الإيقاف", "一時停止中に表示", "일시정지 시 표시", "暂停时显示",
            "पॉज़ होने पर दिखाएं", "Tampilkan saat dijeda", "Hiện khi tạm dừng", "Εμφάνιση σε παύση",
        ],
        "Hide details" => &[
            "Hide details", "Ayrıntıları gizle", "Details ausblenden", "Masquer les détails",
            "Ocultar detalles", "Nascondi dettagli", "Ocultar detalhes", "Скрыть подробности",
            "Сховати деталі", "Ukryj szczegóły", "Details verbergen", "Dölj detaljer",
            "إخفاء التفاصيل", "詳細を隠す", "세부 정보 숨기기", "隐藏详情",
            "विवरण छिपाएं", "Sembunyikan detail", "Ẩn chi tiết", "Απόκρυψη λεπτομερειών",
        ],
        "Album cover style" => &[
            "Album cover style", "Albüm kapağı stili", "Albumcover-Stil", "Style de pochette",
            "Estilo de portada", "Stile copertina", "Estilo da capa", "Стиль обложки",
            "Стиль обкладинки", "Styl okładki", "Albumhoesstijl", "Skivomslagsstil",
            "نمط الغلاف", "アルバムカバースタイル", "앨범 커버 스타일", "专辑封面样式",
            "एल्बम कवर शैली", "Gaya sampul album", "Kiểu bìa album", "Στυλ εξωφύλλου",
        ],
        "Spin cover while playing" => &[
            "Spin cover while playing", "Çalarken kapağı döndür", "Cover beim Abspielen drehen", "Faire tourner la pochette",
            "Girar portada al reproducir", "Ruota copertina", "Girar capa ao tocar", "Вращать обложку при воспроизведении",
            "Обертати обкладинку", "Obracaj okładkę", "Hoes draaien tijdens afspelen", "Snurra omslag",
            "تدوير الغلاف أثناء التشغيل", "再生中にカバーを回転", "재생 중 커버 회전", "播放时旋转封面",
            "चलाते समय कवर घुमाएं", "Putar sampul saat diputar", "Xoay bìa khi phát", "Περιστροφή εξωφύλλου",
        ],
        "Spin speed" => &[
            "Spin speed", "Dönme hızı", "Drehgeschwindigkeit", "Vitesse de rotation",
            "Velocidad de giro", "Velocità rotazione", "Velocidade de rotação", "Скорость вращения",
            "Швидкість обертання", "Prędkość obrotu", "Draaisnelheid", "Rotationshastighet",
            "سرعة الدوران", "回転速度", "회전 속도", "旋转速度",
            "घूमने की गति", "Kecepatan putar", "Tốc độ xoay", "Ταχύτητα περιστροφής",
        ],
        "Parallax live cover (static art)" => &[
            "Parallax live cover (static art)", "Canlı Parallax kapak (statik)", "Parallax-Live-Cover", "Pochette parallaxe",
            "Portada paralaje en vivo", "Copertina parallasse live", "Capa parallax ao vivo", "Живая параллакс-обложка",
            "Жива паралакс-обкладинка", "Żywa okładka paralaksy", "Live parallax-hoes", "Levande parallax-omslag",
            "غلاف بارالاكس حي", "パララックスライブカバー", "패럴랙스 라이브 커버", "视差动态封面",
            "पैरालैक्स लाइव कवर", "Sampul hidup paralaks", "Bìa động parallax", "Ζωντανό εξώφυλλο",
        ],
        "Dynamic Bass Boost & Dual Output" => &[
            "Dynamic Bass Boost & Dual Output", "Dinamik Bas ve Çift Çıkış", "Dynamischer Bass & Dual-Ausgang", "Bass Boost & double sortie",
            "Refuerzo de graves y doble salida", "Bassi dinamici e doppia uscita", "Graves dinâmicos e saída dupla", "Динамический бас и двойной выход",
            "Динамічний бас і подвійний вихід", "Dynamiczny bas i podwójne wyjście", "Dynamische bas & dubbele uitgang", "Dynamisk bas & dubbel utgång",
            "تعزيز الجهير والمخرج المزدوج", "ダイナミックバス & デュアル出力", "다이내믹 베이스 & 듀얼 출력", "动态低音增强与双输出",
            "डायनेमिक बास और डबल आउटपुट", "Bass Dinamis & Output Ganda", "Tăng trầm động & đầu ra kép", "Δυναμικά μπάσα & διπλή έξοδος",
        ],
        "Dynamic bass boost" => &[
            "Dynamic bass boost", "Dinamik bas güçlendirici", "Dynamischer Bass-Boost", "Boost de basses dynamique",
            "Refuerzo dinámico de graves", "Bass boost dinamico", "Reforço dinâmico de graves", "Динамический бас-буст",
            "Динамічний бас-буст", "Dynamiczne podbicie basów", "Dynamische basversterking", "Dynamisk basförstärkning",
            "معزز الجهير الديناميكي", "ダイナミックバスブースト", "다이내믹 베이스 부스트", "动态低音增强",
            "डायनेमिक बास बूस्ट", "Penguat bass dinamis", "Tăng âm trầm động", "Δυναμική ενίσχυση μπάσων",
        ],
        "Dual output device mirror" => &[
            "Dual output device mirror", "Çift ses çıkışı yansıtma", "Doppelter Audioausgang", "Miroir double sortie audio",
            "Espejo de doble salida", "Specchio doppia uscita", "Espelho de saída dupla", "Зеркало на два устройства",
            "Дзеркало на два пристрої", "Kopia na dwa wyjścia", "Dubbel audio-uitvoer", "Dubbel ljudutgång",
            "مرآة إخراج مزدوج", "デュアル出力ミラー", "듀얼 출력 미러", "双音频输出镜像",
            "डुअल आउटपुट मिरर", "Cermin output ganda", "Nhân đôi đầu ra âm thanh", "Διπλή έξοδος ήχου",
        ],
        "Language learning mode (lyrics vocab)" => &[
            "Language learning mode (lyrics vocab)", "Dil öğrenme modu (söz kelimeleri)", "Sprachlernmodus (Songtexte)", "Mode apprentissage des langues",
            "Modo aprendizaje de idiomas", "Modalità apprendimento lingue", "Modo aprender idiomas", "Режим изучения языков",
            "Режим вивчення мов", "Tryb nauki języków", "Taalleermodus", "Språkinlärningsläge",
            "وضع تعلم اللغة", "語学学習モード（歌詞）", "언어 학습 모드 (가사)", "语言学习模式（歌词词汇）",
            "भाषा सीखने का मोड", "Mode belajar bahasa", "Chế độ học ngôn ngữ", "Λειτουργία εκμάθησης γλώσσας",
        ],
        "AI Smart Discovery" => &[
            "AI Smart Discovery", "Yapay Zeka Akıllı Keşif", "KI-Smart-Entdeckung", "Découverte intelligente IA",
            "Descubrimiento inteligente IA", "Scoperta smart IA", "Descoberta inteligente IA", "Умный поиск ИИ",
            "Розумний пошук ШІ", "Inteligentne odkrywanie AI", "AI slimme ontdekking", "AI-smart upptäckt",
            "الاستكشاف الذكي بالذكاء الاصطناعي", "AIスマートディスカバリー", "AI 스마트 디스커버리", "AI 智能发现",
            "AI स्मार्ट डिस्कवरी", "Penemuan Pintar AI", "Khám phá thông minh AI", "Έξυπνη ανακάλυψη AI",
        ],
        "Discover & play" => &[
            "Discover & play", "Keşfet ve çal", "Entdecken & abspielen", "Découvrir et lire",
            "Descubrir y reproducir", "Scopri e riproduci", "Descobrir e tocar", "Найти и включить",
            "Знайти і ввімкнути", "Odkryj i odtwórz", "Ontdek en speel af", "Upptäck och spela",
            "اكتشف وشغّل", "見つけて再生", "발견 및 재생", "发现并播放",
            "खोजें और चलाएं", "Temukan & putar", "Khám phá & phát", "Ανακάλυψη & αναπαραγωγή",
        ],
        "Track Notes & Ratings" => &[
            "Track Notes & Ratings", "Şarkı Notları ve Puanlama", "Titelnotizen & Bewertungen", "Notes et évaluations",
            "Notas y valoraciones", "Note e valutazioni", "Notas e avaliações", "Заметки и оценки",
            "Нотатки та оцінки", "Notatki i oceny", "Notities en beoordelingen", "Anteckningar & betyg",
            "ملاحظات وتقييمات الأغاني", "トラックノート・評価", "트랙 메모 및 별점", "曲目笔记与评分",
            "ट्रैक नोट्स और रेटिंग", "Catatan & Rating Lagu", "Ghi chú & đánh giá", "Σημειώσεις & βαθμολογίες",
        ],
        "Personal note" => &[
            "Personal note", "Kişisel not", "Persönliche Notiz", "Note personnelle",
            "Nota personal", "Nota personale", "Nota pessoal", "Личная заметка",
            "Особиста нотатка", "Notatka osobista", "Persoonlijke notitie", "Personlig anteckning",
            "ملاحظة شخصية", "個人メモ", "개인 메모", "个人笔记",
            "व्यक्तिगत नोट", "Catatan pribadi", "Ghi chú cá nhân", "Προσωπική σημείωση",
        ],
        "Tags (comma-separated)" => &[
            "Tags (comma-separated)", "Etiketler (virgülle ayır)", "Tags (kommagetrennt)", "Tags (séparés par virgule)",
            "Etiquetas (por coma)", "Tag (separati da virgola)", "Tags (por vírgula)", "Теги (через запятую)",
            "Теги (через кому)", "Tagi (po przecinku)", "Tags (kommagescheiden)", "Taggar (komma)",
            "وسوم (مفصولة بفاصلة)", "タグ（カンマ区切り）", "태그 (쉼표 구분)", "标签（逗号分隔）",
            "टैग (कॉमा से अलग)", "Tag (pisahkan koma)", "Thẻ (phân tách bằng dấu phẩy)", "Ετικέτες (με κόμμα)",
        ],
        "Playlist Import (M3U / PLS / XSPF / YTM / Apple)" => &[
            "Playlist Import (M3U / PLS / XSPF / YTM / Apple)", "Liste İçe Aktar (M3U / PLS / XSPF / YTM / Apple)", "Playlist-Import", "Import de playlist",
            "Importar lista", "Importa playlist", "Importar playlist", "Импорт плейлиста",
            "Імпорт плейлиста", "Import playlisty", "Afspeellijst importeren", "Importera spellista",
            "استيراد قائمة تشغيل", "プレイリスト取り込み", "재생목록 가져오기", "导入播放列表",
            "प्लेलिस्ट आयात", "Impor Daftar Putar", "Nhập danh sách phát", "Εισαγωγή λίστας",
        ],
        "Paste playlist content" => &[
            "Paste playlist content", "Liste içeriğini yapıştır", "Playlist-Inhalt einfügen", "Coller le contenu",
            "Pegar contenido", "Incolla contenuto", "Colar conteúdo", "Вставьте содержимое",
            "Вставте вміст", "Wklej zawartość", "Plak inhoud", "Klistra in innehåll",
            "الصق محتوى القائمة", "内容を貼り付け", "목록 내용 붙여넣기", "粘贴播放列表内容",
            "सामग्री पेस्ट करें", "Tempel isi daftar putar", "Dán nội dung", "Επικόλληση περιεχομένου",
        ],
        "Parse playlist" => &[
            "Parse playlist", "Listeyi ayrıştır", "Playlist analysieren", "Analyser la liste",
            "Analizar lista", "Analizza playlist", "Analisar playlist", "Разобрать список",
            "Розібрати список", "Przetwórz listę", "Lijst verwerken", "Tolka spellista",
            "تحليل القائمة", "リストを解析", "목록 분석", "解析列表",
            "लिस्ट विश्लेषण करें", "Urai daftar", "Phân tích danh sách", "Ανάλυση λίστας",
        ],
        "Fetch MusicBrainz metadata" => &[
            "Fetch MusicBrainz metadata", "MusicBrainz bilgisi getir", "MusicBrainz-Metadaten laden", "Métadonnées MusicBrainz",
            "Obtener datos MusicBrainz", "Scarica dati MusicBrainz", "Buscar dados MusicBrainz", "Получить данные MusicBrainz",
            "Отримати дані MusicBrainz", "Pobierz metadane MusicBrainz", "MusicBrainz-metadata ophalen", "Hämta MusicBrainz-data",
            "جلب بيانات MusicBrainz", "MusicBrainz情報を取得", "MusicBrainz 정보 가져오기", "获取 MusicBrainz 元数据",
            "MusicBrainz डेटा लाएं", "Ambil metadata MusicBrainz", "Lấy siêu dữ liệu MusicBrainz", "Λήψη δεδομένων MusicBrainz",
        ],
        "Smart Lights & Integrations" => &[
            "Smart Lights & Integrations", "Akıllı Işıklar ve Entegrasyonlar", "Smart-Lights & Integrationen", "Lumières & intégrations",
            "Luces inteligentes e integraciones", "Luci smart e integrazioni", "Luzes e integrações", "Умный свет и интеграции",
            "Розумне світло й інтеграції", "Inteligentne światła i integracje", "Slimme verlichting", "Smarta lampor",
            "الإضاءة الذكية والتكاملات", "スマートライトと連携", "스마트 조명 및 연동", "智能灯光与集成",
            "स्मार्ट लाइट और एकीकरण", "Lampu Pintar & Integrasi", "Đèn thông minh & tích hợp", "Έξυπνος φωτισμός",
        ],
        "Export anonymized debug bundle" => &[
            "Export anonymized debug bundle", "Anonim tanı paketini dışa aktar", "Diagnosepaket exportieren", "Exporter le rapport de débogage",
            "Exportar diagnóstico anónimo", "Esporta report anonimo", "Exportar diagnóstico anônimo", "Экспорт отчёта диагностики",
            "Експорт звіту діагностики", "Eksportuj pakiet diagnostyczny", "Exporteer diagnosebundel", "Exportera felsökningspaket",
            "تصدير حزمة التشخيص", "匿名診断バンドルを書き出し", "익명 진단 번들 내보내기", "导出匿名诊断包",
            "अनाम डिबग बंडल निर्यात करें", "Ekspor bundel debug anonim", "Xuất gói chẩn đoán ẩn danh", "Εξαγωγή πακέτου διάγνωσης",
        ],
        "Play / Pause" => &[
            "Play / Pause", "Oynat / Duraklat", "Abspielen / Pause", "Lecture / Pause",
            "Reproducir / Pausar", "Riproduci / Pausa", "Reproduzir / Pausar", "Пуск / Пауза",
            "Пуск / Пауза", "Odtwórz / Pauza", "Afspelen / Pauzeren", "Spela / Pausa",
            "تشغيل / إيقاف", "再生 / 一時停止", "재생 / 일시정지", "播放 / 暂停",
            "चलाएं / रोकें", "Putar / Jeda", "Phát / Tạm dừng", "Αναπαραγωγή / Παύση",
        ],
        "Next track" => &[
            "Next track", "Sonraki şarkı", "Nächster Titel", "Piste suivante",
            "Siguiente pista", "Brano successivo", "Próxima faixa", "Следующий трек",
            "Наступний трек", "Następny utwór", "Volgend nummer", "Nästa spår",
            "الأغنية التالية", "次の曲", "다음 곡", "下一首",
            "अगला गाना", "Lagu berikutnya", "Bài tiếp theo", "Επόμενο κομμάτι",
        ],
        "Previous track" => &[
            "Previous track", "Önceki şarkı", "Vorheriger Titel", "Piste précédente",
            "Pista anterior", "Brano precedente", "Faixa anterior", "Предыдущий трек",
            "Попередній трек", "Poprzedni utwór", "Vorig nummer", "Föregående spår",
            "الأغنية السابقة", "前の曲", "이전 곡", "上一首",
            "पिछला गाना", "Lagu sebelumnya", "Bài trước", "Προηγούμενο κομμάτι",
        ],
        "Audio device changed — switched to default output" => &[
            "Audio device changed — switched to default output", "Ses cihazı değişti — varsayılan çıkışa geçildi", "Audiogerät geändert — Standardausgabe aktiv", "Périphérique audio modifié",
            "Dispositivo de audio cambiado", "Dispositivo audio cambiato", "Dispositivo de áudio alterado", "Устройство изменено — выбран выход по умолчанию",
            "Пристрій змінено — вибрано типовий вихід", "Zmieniono urządzenie audio", "Audioapparaat gewijzigd", "Ljudenhet ändrad",
            "تغير جهاز الصوت — تم التبديل للافتراضي", "オーディオ出力を既定に切り替えました", "오디오 장치 변경됨 — 기본 출력으로 전환", "音频设备已变更 — 已切换至默认输出",
            "ऑडियो डिवाइस बदला — डिफ़ॉल्ट आउटपुट सक्रिय", "Perangkat audio berubah — beralih ke default", "Thiết bị âm thanh đã đổi", "Η συσκευή ήχου άλλαξε",
        ],
        "Concerts & Events" => &[
            "Concerts & Events", "Konserler ve Etkinlikler", "Konzerte & Events", "Concerts et événements",
            "Conciertos y eventos", "Concerti ed eventi", "Shows e eventos", "Концерты и события",
            "Концерти та події", "Koncerty i wydarzenia", "Concerten en evenementen", "Konserter och event",
            "الحفلات والفعاليات", "コンサート・イベント", "콘서트 및 이벤트", "演唱会与活动",
            "कॉन्सर्ट और इवेंट", "Konser & Acara", "Hòa nhạc & sự kiện", "Συναυλίες & εκδηλώσεις",
        ],
        "Your city" => &[
            "Your city", "Şehrin", "Deine Stadt", "Ta ville",
            "Tu ciudad", "La tua città", "Sua cidade", "Ваш город",
            "Ваше місто", "Twoje miasto", "Jouw stad", "Din stad",
            "مدينتك", "都市", "도시", "所在城市",
            "आपका शहर", "Kota kamu", "Thành phố của bạn", "Η πόλη σου",
        ],
        "Find artist concerts" => &[
            "Find artist concerts", "Sanatçı konserlerini bul", "Künstlerkonzerte finden", "Trouver des concerts",
            "Buscar conciertos", "Trova concerti", "Buscar shows", "Найти концерты",
            "Знайти концерти", "Znajdź koncerty", "Zoek concerten", "Hitta konserter",
            "البحث عن حفلات", "ライブを検索", "콘서트 찾기", "查找演唱会",
            "कॉन्सर्ट खोजें", "Cari konser", "Tìm hòa nhạc", "Εύρεση συναυλιών",
        ],
        _ => return None,
    };
    Some(table[idx])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eighty_one_unique_languages_cover_core_keys_and_world_markets() {
        assert_eq!(LANGUAGES.len(), 81);
        let mut codes: Vec<&str> = LANGUAGES.iter().map(|l| l.code).collect();
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), 81);
        for lang in LANGUAGES {
            set_lang(lang.code);
            assert_eq!(current().code, lang.code);
            for key in [
                "Home",
                "Search",
                "Podcasts",
                "Your Library",
                "Settings",
                "Language",
                "Window controls",
                "Customization & Appearance",
                "Search history",
                "Public playlists",
                "Play",
                "Delete playlist",
                "Your shows",
                "Saved accounts",
                "Dual lyrics",
                "OBS / Stream Overlay",
            ] {
                assert!(!tr(key).is_empty(), "empty translation for {key} in {}", lang.code);
            }
        }
        set_lang("tr");
        assert_eq!(tr("Settings"), "Ayarlar");
        assert_eq!(tr("Podcasts"), "Podcastler");
        assert_eq!(tr("Saved accounts"), "Kayıtlı hesaplar");
        assert_eq!(tr("OBS / Stream Overlay"), "OBS / Yayın Katmanı");
        assert_eq!(tr_str("PLAYLIST"), "ÇALMA LİSTESİ");
        assert_eq!(tr_str("PROFILE"), "PROFİL");
        assert_eq!(tr_str("SAVED"), "KAYDEDİLENLER");
        assert_eq!(tr_str("Artist"), "Sanatçı");
        assert_eq!(tr_str("Other"), "Diğer");
        assert_eq!(tr_str("Your shows"), "Programların");
        assert_eq!(fmt_duration_long(2 * 3_600_000 + 15 * 60_000), "2 sa 15 dk");

        // Verify world language pack lookup works directly
        set_lang("az");
        assert_eq!(tr("Home"), "Ana səhifə");
        assert_eq!(tr("Saved accounts"), "Yadda saxlanılan hesablar");
        set_lang("zh-TW");
        assert_eq!(tr("Settings"), "設定");
        assert_eq!(tr("Dual lyrics"), "雙語歌詞");

        // Verify compound OS locale parsing
        assert_eq!(parse_locale_tag("zh-TW"), Some("zh-TW"));
        assert_eq!(parse_locale_tag("zh_Hant_HK.UTF-8"), Some("zh-TW"));
        assert_eq!(parse_locale_tag("nb-NO"), Some("no"));
        assert_eq!(parse_locale_tag("fil-PH"), Some("tl"));
        assert_eq!(parse_locale_tag("tr-TR"), Some("tr"));

        // Verify global country/market resolution across continents
        assert_eq!(lang_from_market("TR"), Some("tr"));
        assert_eq!(lang_from_market("AZ"), Some("az"));
        assert_eq!(lang_from_market("KZ"), Some("kk"));
        assert_eq!(lang_from_market("de"), Some("de"));
        assert_eq!(lang_from_market("JP"), Some("ja"));
        assert_eq!(lang_from_market("TW"), Some("zh-TW"));
        assert_eq!(lang_from_market("TH"), Some("th"));
        assert_eq!(lang_from_market("NO"), Some("no"));
        assert_eq!(lang_from_market("IL"), Some("he"));
        assert_eq!(lang_from_market("IR"), Some("fa"));
        assert_eq!(lang_from_market("NG"), Some("ha"));
        assert_eq!(lang_from_market("KE"), Some("sw"));
        assert_eq!(lang_from_market("ZA"), Some("af"));
        assert_eq!(lang_from_market("US"), Some("en"));

        assert_eq!(resolve_and_apply("tr", "US"), "tr");
        assert_eq!(spotirs_core::client::accept_language(), "tr");
        set_lang("en");
    }
}
