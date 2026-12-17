/// Multiple independent lifetime parameters (`'src` for the input buffer, `'cfg` for delimiter config).
/// Because `'src` and `'cfg` are separate, the delimiter config can be dropped earlier
/// while parsed `Record<'src>` values continue borrowing from `'src`!
#[derive(Debug, Clone, Copy)]
pub struct ParserConfig<'cfg> {
    pub pair_sep: &'cfg str,
    pub kv_sep: &'cfg str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Record<'src> {
    pub key: &'src str,
    pub value: &'src str,
}

pub struct BorrowedParser<'src, 'cfg> {
    source: &'src str,
    config: ParserConfig<'cfg>,
}

impl<'src, 'cfg> BorrowedParser<'src, 'cfg> {
    pub fn new(source: &'src str, config: ParserConfig<'cfg>) -> Self {
        Self { source, config }
    }

    /// Notice the return lifetime is tied ONLY to `'src`, NOT `'cfg`.
    pub fn parse_records(&self) -> Vec<Record<'src>> {
        self.source
            .split(self.config.pair_sep)
            .filter_map(|chunk| {
                let trimmed = chunk.trim();
                if trimmed.is_empty() {
                    return None;
                }
                let (key, value) = trimmed.split_once(self.config.kv_sep)?;
                Some(Record {
                    key: key.trim(),
                    value: value.trim(),
                })
            })
            .collect()
    }
}

/// Lifetime outlives bound (`'long: 'short`): `'long` lives at least as long as `'short`,
/// allowing covariance coercion from `&'long str` to `&'short str`.
pub fn pick_with_fallback<'long: 'short, 'short>(
    primary: Option<&'short str>,
    fallback: &'long str,
) -> &'short str {
    primary.unwrap_or(fallback)
}

/// Lifetime bound on generic type `T: 'a` (all references inside `T` outlive `'a`).
#[derive(Debug)]
pub struct ScopedRef<'a, T: 'a> {
    pub item: &'a T,
}

/// Higher-ranked trait bound (`for<'a>`): applies a zero-copy projection to every record key.
pub fn count_matching_keys<F>(records: &[Record<'_>], predicate: F) -> usize
where
    F: for<'a> Fn(&'a str) -> bool,
{
    records.iter().filter(|r| predicate(r.key)).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multi_lifetime_decouples_config_from_source() {
        let source = String::from("host=127.0.0.1; port=3000; env=prod");
        let records = {
            let pair_sep = String::from(";");
            let kv_sep = String::from("=");
            let parser = BorrowedParser::new(
                &source,
                ParserConfig {
                    pair_sep: &pair_sep,
                    kv_sep: &kv_sep,
                },
            );
            parser.parse_records()
        }; // `pair_sep` & `kv_sep` (`'cfg`) dropped here, while `records` (`'src`) lives on!

        assert_eq!(
            records,
            vec![
                Record { key: "host", value: "127.0.0.1" },
                Record { key: "port", value: "3000" },
                Record { key: "env", value: "prod" },
            ]
        );
        assert_eq!(count_matching_keys(&records, |k| k.starts_with('p')), 1);
    }

    #[test]
    fn outlives_bound_and_scoped_ref() {
        let long_fallback: &'static str = "default";
        let local = String::from("override");
        assert_eq!(pick_with_fallback(Some(&local), long_fallback), "override");
        assert_eq!(pick_with_fallback(None, long_fallback), "default");

        let wrapped = ScopedRef { item: &local };
        assert_eq!(wrapped.item, "override");
    }
}
