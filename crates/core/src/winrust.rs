//! What WinRust understands: the pages of its settings, and the questions to its file search. It is a collection of programs
//! that stand in for parts of Windows, and each of them can be there without the others.

/// What its settings get to hear for a page of the ones of Windows. `None`: it has no such page, and would show its first one
/// instead, so Windows has to show its own.
pub fn page(address: &str) -> Option<&'static str> {
    // Not the colours: that page is about its own look, with those of Windows far below.
    Some(match address.to_ascii_lowercase().strip_prefix("ms-settings:")? {
        "" => "",
        // The warmer colours of the evening are on the page of the display.
        "display" | "nightlight" => "display",
        // So is the volume of each program on that of the sound. By its own name it would be taken for the page of the apps.
        "sound" | "apps-volume" => "sound",
        "bluetooth" => "bluetooth",
        "network" | "network-status" | "network-wifi" | "network-vpn" | "network-proxy" | "network-mobilehotspot" => "network",
        // That switch is next to Bluetooth there.
        "network-airplanemode" => "airplane",
        "personalization-background" | "lockscreen" => "wallpaper",
        "appsfeatures" => "apps",
        "defaultapps" => "defaultapps",
        "windowsupdate" => "update",
        "powersleep" => "power",
        "about" => "about",
        _ => return None,
    })
}

/// The most its service reads of one question, in bytes.
const MOST: usize = 4096;

/// A question to the service: the words, then a line for each folder to leave out. `D:\Builds` is that folder, `\.git` any
/// of that name. It answers with a hundred paths at most, so what is of no use must not take their place.
pub fn question<'a>(words: &str, without: impl IntoIterator<Item = &'a str>) -> String {
    let mut out: String = words.chars().filter(|c| !c.is_control()).collect();
    for w in without {
        if out.len() + 1 + w.len() <= MOST {
            out.push('\n');
            out.push_str(w);
        }
    }
    out
}

/// What the user told WinRust to leave out, as lines for a question. In the file a name may stand without the backslash.
pub fn left_out(file: &str) -> Vec<String> {
    let lines = file.trim_start_matches('\u{feff}').lines().map(|l| l.trim().replace('/', "\\")).filter(|l| !l.is_empty() && !l.starts_with('#'));
    lines.map(|l| if l.as_bytes().get(1) == Some(&b':') || l.starts_with('\\') { l } else { format!("\\{l}") }).collect()
}

/// The paths of an answer. Its last line can be `... 419 more`, and there are some that begin with a sign of their own.
pub fn paths(answer: &str) -> impl Iterator<Item = &str> {
    answer.lines().filter(|l| l.as_bytes().first().is_some_and(u8::is_ascii_alphabetic) && l.get(1..3) == Some(":\\"))
}

/// Whether a path lies somewhere in a folder.
pub fn within(path: &str, folder: &str) -> bool {
    path.get(..folder.len()).is_some_and(|p| p.eq_ignore_ascii_case(folder)) && path[folder.len()..].starts_with('\\')
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_pages_it_has_leave_the_settings_of_windows() {
        assert_eq!(page("ms-settings:"), Some(""));
        assert_eq!(page("MS-Settings:Display"), Some("display"));
        for other in [
            "ms-settings:printers",
            "ms-settings:storagesense",
            "ms-settings:appsfeatures-app?Some_app",
            "ms-settings:taskbar",
            "ms-settings:personalization-colors",
            "ms-settings-connectabledevices:x",
            "https://example.com",
            "",
        ] {
            assert_eq!(page(other), None, "{other}");
        }
    }
    /// It looks for the first of these words that is in what it gets, and takes the first page if there is none.
    #[test]
    fn its_settings_understand_each_page() {
        const KEYS: [&[&str]; 10] = [
            &["display"],
            &["sound"],
            &["power", "battery", "storage"],
            &["network", "wifi", "ethernet", "dns"],
            &["bluetooth", "airplane"],
            &["apps"],
            &["defaultapps", "default"],
            &["update"],
            &["personal", "color", "theme"],
            &["wallpaper", "lockscreen"],
        ];
        let goes = |address: &str| {
            let word = page(address).unwrap();
            // That one is looked for before all others.
            if word == "defaultapps" {
                Some(6)
            } else {
                KEYS.iter().position(|k| k.iter().any(|k| word.contains(k)))
            }
        };
        let all = [
            "display",
            "nightlight",
            "sound",
            "apps-volume",
            "powersleep",
            "network-wifi",
            "network-mobilehotspot",
            "bluetooth",
            "network-airplanemode",
            "appsfeatures",
            "defaultapps",
            "windowsupdate",
            "personalization-background",
            "lockscreen",
        ];
        assert_eq!(all.map(|p| goes(&format!("ms-settings:{p}")).unwrap()), [0, 0, 1, 1, 2, 3, 3, 4, 4, 5, 6, 7, 9, 9]);
    }
    #[test]
    fn a_question_has_a_line_for_each_folder_to_leave_out() {
        assert_eq!(question("bill 2026", [r"C:\Users\Me\AppData", r"\.git"]), "bill 2026\nC:\\Users\\Me\\AppData\n\\.git");
        // Nothing that was typed can become a line of its own, or a question of another kind.
        assert_eq!(question("a\n\u{2}C:\\\u{2}b", []), "aC:\\b");
        let long = "x".repeat(MOST);
        assert_eq!(question("a", [long.as_str(), r"\b"]), "a\n\\b");
    }
    #[test]
    fn reads_what_the_user_leaves_out() {
        assert_eq!(left_out("\u{feff}# mine\r\nD:\\Builds\r\n\r\n W: \r\nnode_modules\nAppData/Local/Temp\n\\x"), [r"D:\Builds", "W:", r"\node_modules", r"\AppData\Local\Temp", r"\x"]);
    }
    #[test]
    fn an_answer_has_lines_that_are_no_paths() {
        let answer = "C:\\Users\\Me\\Bill.pdf\r\n\u{1}calc\t4\nD:\\łódź\n\n... 419 more (page:2)\nł:\\x\n";
        assert_eq!(paths(answer).collect::<Vec<_>>(), [r"C:\Users\Me\Bill.pdf", r"D:\łódź"]);
    }
    #[test]
    fn a_folder_is_more_than_the_beginning_of_a_path() {
        assert!(within(r"c:\users\ME\bill.txt", r"C:\Users\Me"));
        for p in [r"C:\Users\Meike\bill.txt", r"C:\Users\Me", r"C:\Us", "C:\\Users\\M\u{142}\\x"] {
            assert!(!within(p, r"C:\Users\Me"), "{p}");
        }
    }
}
