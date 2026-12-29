//! English grammar for lists whose caller has already chosen an inline layout.
//! Items are already rendered: escaping, quoting, order, and deduplication belong
//! to the caller. Vertical lists and syntax must not pass through this formatter.

#[derive(Clone, Copy, Debug)]
pub enum Conjunction {
    And,
    Or,
}

impl Conjunction {
    pub fn join(self, items: &[impl AsRef<str>]) -> String {
        self.join_with(items, str::to_owned)
    }

    /// Render separators separately so emphasis on items cannot leak into them.
    pub fn join_with(
        self,
        items: &[impl AsRef<str>],
        mut separator: impl FnMut(&str) -> String,
    ) -> String {
        let last_separator = match (self, items.len()) {
            (Self::And, 2) => " and ",
            (Self::And, _) => ", and ",
            (Self::Or, 2) => " or ",
            (Self::Or, _) => ", or ",
        };
        let mut output = String::new();
        for (index, item) in items.iter().enumerate() {
            if index > 0 {
                output.push_str(&separator(if index == items.len() - 1 {
                    last_separator
                } else {
                    ", "
                }));
            }
            output.push_str(item.as_ref());
        }
        output
    }
}

#[cfg(test)]
mod tests {
    use super::Conjunction::{And, Or};

    #[test]
    fn cardinalities_and_conjunctions_use_oxford_commas() {
        let items = ["a", "b", "c", "d"];
        for (conjunction, expected) in [
            (And, ["", "a", "a and b", "a, b, and c", "a, b, c, and d"]),
            (Or, ["", "a", "a or b", "a, b, or c", "a, b, c, or d"]),
        ] {
            for (count, expected) in expected.into_iter().enumerate() {
                assert_eq!(conjunction.join(&items[..count]), expected);
            }
        }
    }

    #[test]
    fn rendered_items_are_unchanged_and_only_separators_are_styled() {
        let items = [r" 'b\n' ", "<bold>a</bold>", r" 'b\n' "];
        assert_eq!(
            And.join_with(&items, |text| format!("<normal>{text}</normal>")),
            " 'b\\n' <normal>, </normal><bold>a</bold><normal>, and </normal> 'b\\n' "
        );
        assert_eq!(Or.join(&["", "a"]), " or a");
        assert_eq!(And.join_with(&["only"], |_| panic!("no separator")), "only");
    }
}
