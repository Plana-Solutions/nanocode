use serde_json::Value;

pub const PAGES_AT_ONCE: u32 = 10;
pub const PAGES_PER_READ: u32 = 20;
pub const MAX_DOCUMENT_BYTES: u64 = 10 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plan {
    Document,
    Render { first: u32, last: u32 },
}

pub fn requested(input: &Value) -> Result<Option<(u32, u32)>, String> {
    let Some(value) = input.get("pages") else {
        return Ok(None);
    };
    let value = value
        .as_str()
        .ok_or("invalid pages; use a page or inclusive range such as 1-5")?;
    if value.len() > 32 {
        return Err("invalid pages".into());
    }
    let mut parts = value.split('-');
    let first = parts
        .next()
        .and_then(|s| s.trim().parse::<u32>().ok())
        .ok_or("invalid pages")?;
    let last = match parts.next() {
        Some(s) => s.trim().parse::<u32>().map_err(|_| "invalid pages")?,
        None => first,
    };
    if parts.next().is_some() || first == 0 || last < first {
        return Err("invalid pages".into());
    }
    if last - first >= PAGES_PER_READ {
        return Err(format!(
            "PDF reads are limited to {PAGES_PER_READ} pages per request"
        ));
    }
    Ok(Some((first, last)))
}

pub fn plan(requested: Option<(u32, u32)>, total: u32, size: u64) -> Result<Plan, String> {
    let (first, last) = range(requested, total)?;
    if requested.is_none() && total <= PAGES_AT_ONCE && size <= MAX_DOCUMENT_BYTES {
        Ok(Plan::Document)
    } else {
        Ok(Plan::Render { first, last })
    }
}

pub fn range(requested: Option<(u32, u32)>, total: u32) -> Result<(u32, u32), String> {
    if total == 0 {
        return Err("PDF has no readable pages".into());
    }
    let (first, last) = requested.unwrap_or((1, total.min(PAGES_AT_ONCE)));
    if last > total {
        return Err(format!("pages must be within 1-{total}"));
    }
    Ok((first, last))
}

pub fn page_label(page: u32, total: u32) -> String {
    format!("PDF page {page} of {total}\n")
}

pub fn more(total: u32, last: u32) -> Option<String> {
    (last < total).then(|| {
        format!(
            "This PDF has {total} pages; pages 1-{last} are shown. Use the pages parameter to read more (e.g., pages: \"{}-{}\"). Maximum {PAGES_PER_READ} pages per request.",
            last + 1,
            (last + PAGES_AT_ONCE).min(total)
        )
    })
}
