//! Public navigation data only. Screens are in task and step order. Command
//! entries use the pinned command's short description and usage, plus the
//! destinations and old spellings from the task map. Never execute this text.
use crate::app::CliTab;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Screen {
    pub id: &'static str,
    pub title: &'static str,
    pub question: &'static str,
    pub shortcut: &'static str,
    pub inputs: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Entry {
    pub tool: CliTab,
    pub version: &'static str,
    pub command: &'static str,
    routes: &'static str,
    pub summary: &'static str,
    pub usage: &'static str,
    pub old_names: &'static str,
}

pub(super) const TOOLS: [CliTab; 7] = [
    CliTab::Md,
    CliTab::Me,
    CliTab::Mk,
    CliTab::Mnemonic,
    CliTab::Mr,
    CliTab::Ms,
    CliTab::Mt,
];

fn columns<const N: usize>(line: &'static str) -> [&'static str; N] {
    let mut fields = line.split('\t');
    let out = std::array::from_fn(|_| fields.next().expect("missing catalogue column"));
    assert!(fields.next().is_none());
    out
}

pub(super) fn screens() -> impl Iterator<Item = Screen> {
    include_str!("screens.tsv").lines().map(|line| {
        let [id, title, question, shortcut, inputs] = columns(line);
        Screen {
            id,
            title,
            question,
            shortcut,
            inputs,
        }
    })
}

pub(super) fn entries() -> impl Iterator<Item = Entry> {
    include_str!("commands.tsv").lines().map(|line| {
        let [tool, version, command, routes, summary, usage, old_names] = columns(line);
        Entry {
            tool: CliTab::from_bin_name(tool).expect("unknown tool"),
            version,
            command,
            routes,
            summary,
            usage,
            old_names,
        }
    })
}

impl Entry {
    pub fn has(self, screen: Screen) -> bool {
        self.routes.split(',').any(|route| route == screen.id)
    }

    pub fn matches(self, needle: &str) -> bool {
        if needle.is_empty() {
            return true;
        }
        let contains = |word: &str| word.to_lowercase().contains(needle);
        contains(&format!("{} {}", self.tool.bin_name(), self.command))
            || (self.tool == CliTab::Mk
                && self.command == "encode"
                && ["--in", "--keys", "mk encode --keys", "mk encode --in"].contains(&needle))
            || (self.old_names != "-" && contains(self.old_names))
            || screens().any(|s| self.has(s) && (contains(s.title) || contains(s.shortcut)))
            || (self.command == "inspect"
                && matches!(self.tool, CliTab::Md | CliTab::Mk | CliTab::Mt)
                && contains(&format!("{} repair", self.tool.bin_name())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn catalog_matches_pins_and_routes() {
        assert_eq!(
            TOOLS.into_iter().collect::<BTreeSet<_>>(),
            CliTab::ALL.iter().copied().collect()
        );
        assert!(TOOLS.windows(2).all(|w| w[0].bin_name() < w[1].bin_name()));
        let all: Vec<_> = screens().collect();
        assert_eq!(all.len(), 40);
        for group in all.as_chunks::<4>().0 {
            for (step, s) in group.iter().enumerate() {
                assert_eq!(s.title, group[0].title);
                assert!(s.id.ends_with(&format!("/{}", step + 1)));
                assert!(entries().any(|e| e.has(*s)), "{}", s.id);
            }
        }
        let mut keys = BTreeSet::new();
        for e in entries() {
            assert!(keys.insert((e.tool, e.command)));
            let tool = e.tool.bin_name();
            let pin = crate::cli_version::pinned_version_for(tool).unwrap();
            assert_eq!(pin, format!("{tool} {}", e.version));
            assert!(!e.summary.is_empty() && !e.usage.is_empty());
            for route in e.routes.split(',') {
                assert!(screens().any(|s| s.id == route) || route == format!("reference/{tool}"));
            }
        }
        assert_eq!(keys.len(), 91);
        for word in [
            "--archetype",
            "--template",
            "md repair",
            "read a damaged backup",
            "mt inspect",
        ] {
            assert!(entries().any(|e| e.matches(word)), "{word}");
        }
        assert!(!entries().any(|e| e.matches("invalid record 123456")));
    }
}
