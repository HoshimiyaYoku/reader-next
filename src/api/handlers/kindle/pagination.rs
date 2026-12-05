use serde::Deserialize;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

#[derive(Clone, Copy, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub(super) enum FontSize {
    Small,
    #[default]
    Medium,
    Large,
    #[serde(rename = "extra-large")]
    ExtraLarge,
    #[serde(rename = "largest")]
    Largest,
}

impl FontSize {
    pub(super) const CHOICES: [Self; 5] = [
        Self::Small,
        Self::Medium,
        Self::Large,
        Self::ExtraLarge,
        Self::Largest,
    ];

    pub(super) fn from_cookie(cookie: Option<&str>) -> Self {
        Self::CHOICES
            .into_iter()
            .find(|size| Some(size.value()) == cookie)
            .unwrap_or_default()
    }

    pub(super) fn value(self) -> &'static str {
        match self {
            Self::Small => "small",
            Self::Medium => "medium",
            Self::Large => "large",
            Self::ExtraLarge => "extra-large",
            Self::Largest => "largest",
        }
    }

    pub(super) fn pixels(self) -> usize {
        match self {
            Self::Small => 18,
            Self::Medium => 22,
            Self::Large => 26,
            Self::ExtraLarge => 30,
            Self::Largest => 34,
        }
    }

    // Estimate wrapped rows on a narrow display in half-width columns.
    // Browsers still wrap each page normally for their actual viewport and font.
    fn page_dimensions(self) -> (usize, usize) {
        match self {
            Self::Small => (56, 27),
            Self::Medium => (46, 24),
            Self::Large => (40, 19),
            Self::ExtraLarge => (34, 18),
            Self::Largest => (30, 17),
        }
    }
}

pub(super) struct ChapterPage<'a> {
    pub text: &'a str,
    pub start: usize,
    pub previous: Option<usize>,
    pub next: Option<usize>,
    pub number: usize,
    pub total: usize,
}

pub(super) fn chapter_page(text: &str, at: usize, size: FontSize) -> ChapterPage<'_> {
    let (columns_per_row, rows_per_page) = size.page_dimensions();
    let starts = page_starts(text, columns_per_row, rows_per_page);
    let index = starts.partition_point(|&start| start <= at) - 1;
    let start = starts[index];
    let next = starts.get(index + 1).copied();
    ChapterPage {
        text: &text[start..next.unwrap_or(text.len())],
        start,
        previous: index.checked_sub(1).map(|previous| starts[previous]),
        next,
        number: index + 1,
        total: starts.len(),
    }
}

fn page_starts(text: &str, columns_per_row: usize, rows_per_page: usize) -> Vec<usize> {
    let mut starts = vec![0];
    let mut row = 1;
    let mut columns = 0;
    for (offset, grapheme) in text.grapheme_indices(true) {
        let newline = matches!(grapheme, "\r\n" | "\r" | "\n");
        let width = if grapheme == "\t" {
            8 - columns % 8
        } else {
            grapheme.width_cjk()
        };
        if newline || columns + width > columns_per_row {
            if row == rows_per_page {
                let boundary = if newline {
                    offset + grapheme.len()
                } else {
                    offset
                };
                if boundary < text.len() {
                    starts.push(boundary);
                }
                row = 1;
            } else {
                row += 1;
            }
            columns = 0;
        }
        if !newline {
            columns += if grapheme == "\t" && columns == 0 {
                8
            } else {
                width
            };
        }
    }
    starts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_graphemes_windows_newlines_and_blank_lines() {
        let text = "甲乙a\u{0301}👨‍👩‍👧\r\n\r\n丙";
        let starts = page_starts(text, 2, 1);
        let pages: Vec<_> = starts
            .iter()
            .enumerate()
            .map(|(index, &start)| {
                &text[start..starts.get(index + 1).copied().unwrap_or(text.len())]
            })
            .collect();
        assert_eq!(pages, ["甲", "乙", "a\u{0301}", "👨‍👩‍👧\r\n", "\r\n", "丙"]);
        assert_eq!(page_starts("甲\n", 2, 1), [0]);
    }

    #[test]
    fn font_changes_keep_the_requested_text_in_view() {
        let text = "一行中英文 abc\n".repeat(80);
        let previous_page = chapter_page(&text, 0, FontSize::Medium);
        let page = chapter_page(&text, previous_page.next.unwrap(), FontSize::Medium);
        assert_eq!(page.number, 2);
        assert_eq!(page.previous, Some(0));

        let resized = chapter_page(&text, page.start, FontSize::Large);
        assert!(resized.total > page.total);
        assert!(resized.start <= page.start);
        assert!(resized.next.unwrap() > page.start);

        let last = chapter_page(&text, usize::MAX, FontSize::Small);
        assert_eq!(last.number, last.total);
        assert_eq!(last.next, None);

        let empty = chapter_page("", usize::MAX, FontSize::Large);
        assert_eq!(empty.text, "");
        assert_eq!((empty.number, empty.total), (1, 1));
        assert_eq!(empty.previous, None);
        assert_eq!(empty.next, None);
    }

    #[test]
    fn larger_type_plus_longer_pages() {
        let text = "字".repeat(1000);
        let biggest = chapter_page(&text, 0, FontSize::Largest);
        assert_eq!(FontSize::from_cookie(Some("largest")).pixels(), 34);
        assert_eq!(FontSize::from_cookie(Some("extra-large")).pixels(), 30);
        assert!(biggest.text.chars().count() > 180);
    }
}
