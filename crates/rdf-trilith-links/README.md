# rdf-trilith-links

Typed markdown links, wiki links and autolinks that convert into each other.

## Install

```toml
[dependencies]
rdf-trilith-links = { git = "https://github.com/symbolith/rdf-trilith" }
```

## Usage

`Link::parse` reads one link in any of the three spellings.
Writing goes through the form: convert the `Link` into the form you want, then `to_string()`.
`Link::scan` finds every link in a text.

```rust
use rdf_trilith_links::{Autolink, ConversionError, Link, MarkdownLink, Target, WikiLink};

let link = Link::parse(r"[a\*b](x\_y)")?;
assert_eq!(link.text.as_deref(), Some("a*b"));
assert_eq!(link.target, Target::parse("x_y")?);

let link = Link::parse("[[a/x#s|shown]]")?;
assert_eq!(MarkdownLink::try_from(&link)?.to_string(), "[shown](a/x#s)");
assert_eq!(WikiLink::try_from(&link)?.to_string(), "[[a/x#s|shown]]");
assert_eq!(Autolink::try_from(&link), Err(ConversionError::UnsupportedText));

// a link built in code
let link = Link { target: Target::parse("https://example.org/b")?, text: None, title: None };
assert_eq!(Autolink::try_from(&link)?.to_string(), "<https://example.org/b>");
assert_eq!(MarkdownLink::try_from(&link)?.to_string(), "[](https://example.org/b)");

# #[cfg(feature = "scanner")]
# {
// with the feature `scanner`
let text = "See [a](x) and [[offers]], not `[code](y)`.";
let found: Vec<&str> = Link::scan(text).map(|(_, span)| &text[span]).collect();
assert_eq!(found, ["[a](x)", "[[offers]]"]);
# }
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Docs

- [Overview](docs/index.md): target cases, semantics, compatibility with Obsidian and GitHub
- [Link forms](docs/link-forms.md): the grammar of the three spellings

## License

MIT OR Apache-2.0
