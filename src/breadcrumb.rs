use crate::labels::Labels;

/// One item of a custom breadcrumb trail. An empty `url` is not a link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Crumb {
    url: String,
    title: String,
    icon: String,
}

impl Crumb {
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            url: String::new(),
            title: title.into(),
            icon: String::new(),
        }
    }

    /// Where the item goes (`/catalogs/groups`).
    #[must_use]
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = url.into();
        self
    }

    /// The classes of an `<i>` shown before the title (`fa fa-users`).
    #[must_use]
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = icon.into();
        self
    }

    fn label(&self) -> String {
        let icon = if self.icon.is_empty() {
            String::new()
        } else {
            format!("<i class=\"{}\"></i> ", escape(&self.icon))
        };

        format!("{icon}{}", escape(&self.title))
    }
}

/// The page a breadcrumb is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Page {
    Index,
    Edit,
    Create,
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn link(url: &str, label: &str) -> String {
    format!(
        "<li class=\"breadcrumb-item\"><a href=\"{}\">{label}</a></li>",
        escape(url)
    )
}

fn active(label: &str) -> String {
    format!("<li class=\"breadcrumb-item active\">{label}</li>")
}

/// The breadcrumb's HTML, in the shape PHP's `generateBreadcrumb` has, without its layout whitespace.
///
/// `list_url` is the listing's address, which the edit and create pages link back to (PHP linked the
/// edited record's address instead). Titles and icons are escaped, which PHP did not do, and `{{` is
/// broken so Vue never reads it as an interpolation: the HTML goes inside a Vue template.
pub(crate) fn render(trail: &[Crumb], page: Page, list_url: &str, title: &str, labels: &Labels) -> String {
    let last = match page {
        Page::Index => String::new(),
        Page::Edit => active(&format!("<i class=\"far fa-pencil\"></i> {}", labels.get("editar"))),
        Page::Create => active(&format!(
            "<i class=\"far fa-plus-circle\"></i> {}",
            labels.get("agregar")
        )),
    };
    let mut items = String::new();

    if trail.is_empty() {
        match page {
            Page::Index => items.push_str(&active(&escape(title))),
            _ => items.push_str(&link(list_url, &escape(title))),
        }
    }
    for (index, crumb) in trail.iter().enumerate() {
        let is_last = index + 1 == trail.len();
        items.push_str(&match (page, crumb.url.is_empty(), is_last) {
            (Page::Index, true, _) => active(&crumb.label()),
            (Page::Index, false, _) => link(&crumb.url, &crumb.label()),
            (_, _, true) => link(list_url, &crumb.label()),
            (_, true, false) => active(&crumb.label()),
            (_, false, false) => link(&crumb.url, &crumb.label()),
        });
    }

    let html = format!("<ol class=\"breadcrumb float-sm-right float-sm-end\">{items}{last}</ol>");

    html.replace("{{", "{\u{200b}{")
}
