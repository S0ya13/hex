//! Labs › Google Meet speaker names strings: the Labs card title
//! and summary.
//!
//! Not yet reviewed by native speakers, like their neighbouring tables.

/// Columns: Polish, Chinese (Simplified), Japanese, German, Spanish, Ukrainian.
#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, [&str; 6])] = &[
    ("Google Meet speaker names", ["Nazwy mówców w aplikacji Google Meet", "Google Meet 应用中的说话人姓名", "Google Meet アプリでの話者名", "Sprechernamen in der Google Meet-App", "Nombres de hablantes en la app de Google Meet", "Імена мовців у застосунку Google Meet"]),
    ("Name remote speakers in Google Meet calls, from who the Meet window shows speaking", ["Nazywaj zdalnych mówców w rozmowach Google Meet na podstawie tego, kogo okno Meet pokazuje jako mówiącego", "根据 Google Meet 窗口显示的发言者，为 Google Meet 通话中的远程说话人命名", "Google Meet の通話で、Meet のウィンドウに話している人として表示された人からリモートの話者に名前を付けます", "Benennt entfernte Sprecher in Google Meet-Anrufen danach, wen das Meet-Fenster als sprechend zeigt", "Pone nombre a los hablantes remotos en las llamadas de Google Meet, según a quién muestra hablando la ventana de Meet", "Називає віддалених мовців у дзвінках Google Meet за тим, кого вікно Meet показує як мовця"]),
];

pub(super) const FRENCH: &[(&str, &str)] = &[
    (
        "Google Meet speaker names",
        "Noms des intervenants dans l'app Google Meet",
    ),
    (
        "Name remote speakers in Google Meet calls, from who the Meet window shows speaking",
        "Nommez les intervenants distants des appels Google Meet, d'après la personne que la fenêtre de Meet montre en train de parler",
    ),
];

pub(super) const PORTUGUESE: &[(&str, &str)] = &[
    (
        "Google Meet speaker names",
        "Nomes de quem fala no app Google Meet",
    ),
    (
        "Name remote speakers in Google Meet calls, from who the Meet window shows speaking",
        "Dê nome a quem fala remotamente nas chamadas do Google Meet, a partir de quem a janela do Meet mostra falando",
    ),
];

pub(super) const RUSSIAN: &[(&str, &str)] = &[
    (
        "Google Meet speaker names",
        "Имена говорящих в приложении Google Meet",
    ),
    (
        "Name remote speakers in Google Meet calls, from who the Meet window shows speaking",
        "Называть удалённых говорящих в звонках Google Meet по тому, кого окно Meet показывает говорящим",
    ),
];

pub(super) const HUNGARIAN: &[(&str, &str)] = &[
    (
        "Google Meet speaker names",
        "Beszélők neve a Google Meet alkalmazásban",
    ),
    (
        "Name remote speakers in Google Meet calls, from who the Meet window shows speaking",
        "Megnevezi a távoli beszélőket a Google Meet-hívásokban az alapján, hogy a Meet ablaka kit mutat beszélőként",
    ),
];

pub(super) const TURKISH: &[(&str, &str)] = &[
    (
        "Google Meet speaker names",
        "Google Meet uygulamasında konuşmacı adları",
    ),
    (
        "Name remote speakers in Google Meet calls, from who the Meet window shows speaking",
        "Google Meet görüşmelerinde uzak konuşmacıları, Meet penceresinin konuşuyor gösterdiği kişiye göre adlandırın",
    ),
];
