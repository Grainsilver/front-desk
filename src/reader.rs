use crate::error::AppError;

const MAX_PAGES: usize = 60;
const MAX_CHARACTERS: usize = 100_000;

// Reads the words out of a PDF, one text for each page.
pub fn read_pdf(file: Vec<u8>) -> Result<Vec<String>, AppError> {
    let refuse = |message: &str| Err(AppError::BadRequest(message.to_string()));

    if !file.starts_with(b"%PDF") {
        return refuse("that isn't a PDF file");
    }

    let unreadable = |_| {
        AppError::BadRequest(
            "we couldn't read that PDF. It may be damaged or locked with a password".to_string(),
        )
    };
    let document = pdf_oxide::PdfDocument::from_bytes(file).map_err(unreadable)?;
    let count = document.page_count().map_err(unreadable)?;

    if count > MAX_PAGES {
        return refuse("that document is too long. Split it into parts of 60 pages or fewer");
    }

    let pages = (0..count)
        .map(|page| document.extract_text(page).map(|text| tidy(&text)))
        .collect::<Result<Vec<_>, _>>()
        .map_err(unreadable)?;

    let length: usize = pages.iter().map(|page| page.chars().count()).sum();
    if length < 40 {
        return refuse("we found no text in that PDF. It may be damaged, or a scan, which is only a picture");
    }
    if length > MAX_CHARACTERS {
        return refuse("that document has too much text. Split it into smaller parts");
    }
    Ok(pages)
}

// Postgres can't store a zero character, and extra spaces only get in the way.
fn tidy(text: &str) -> String {
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    lines.join("\n").replace('\0', "").trim().to_string()
}

// Cuts a page into parts of at most `limit` characters, between paragraphs, lines or
// sentences where it can. Every word ends up in a part.
pub fn cut(text: &str, limit: usize) -> Vec<String> {
    let mut parts = Vec::new();
    let mut rest = text.trim();

    while rest.chars().count() > limit {
        let end = rest.char_indices().nth(limit).map_or(rest.len(), |(index, _)| index);
        let window = &rest[..end];
        let split = ["\n\n", "\n", ". ", " "]
            .iter()
            .find_map(|mark| window.rfind(mark).filter(|at| *at > end / 3).map(|at| at + mark.len()))
            .unwrap_or(end);

        parts.push(rest[..split].trim().to_string());
        rest = rest[split..].trim_start();
    }
    if !rest.is_empty() {
        parts.push(rest.to_string());
    }
    parts
}

// Puts neighbouring pages together, so a long document needs only a few questions to the AI.
// Each piece keeps the page number of every part in it.
pub fn bundle(pages: &[String], limit: usize) -> Vec<Vec<(i32, String)>> {
    let mut pieces: Vec<Vec<(i32, String)>> = Vec::new();
    let mut size = 0;

    for (text, page) in pages.iter().zip(1..) {
        for part in cut(text, limit) {
            let length = part.chars().count();
            match pieces.last_mut() {
                Some(piece) if size + length <= limit => {
                    piece.push((page, part));
                    size += length;
                }
                _ => {
                    pieces.push(vec![(page, part)]);
                    size = length;
                }
            }
        }
    }
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_lost_when_a_page_is_cut() {
        let text = "First part here. Second part, a bit longer.\n\nÁ third part — with dashes. ".repeat(40);
        let parts = cut(&text, 200);

        assert!(parts.len() > 5);
        assert!(parts.iter().all(|part| part.chars().count() <= 200));

        let words = |text: &str| text.split_whitespace().map(str::to_string).collect::<Vec<_>>();
        assert_eq!(words(&parts.join(" ")), words(&text));
    }

    #[test]
    fn one_endless_word_is_still_cut() {
        assert_eq!(cut(&"é".repeat(450), 200).len(), 3);
    }

    #[test]
    fn short_pages_share_a_piece() {
        let pages = ["a".repeat(60), "b".repeat(30), String::new(), "c".repeat(150)];
        let pieces = bundle(&pages, 100);
        let numbers: Vec<Vec<i32>> =
            pieces.iter().map(|piece| piece.iter().map(|(page, _)| *page).collect()).collect();
        assert_eq!(numbers, [vec![1, 2], vec![4], vec![4]]);
    }

    #[test]
    fn other_files_are_refused() {
        assert!(read_pdf(b"hello".to_vec()).is_err());
        assert!(read_pdf(b"%PDF-1.4 broken".to_vec()).is_err());
    }
}
