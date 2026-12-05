//! Zero-shot groups: the maximum AudioSet class score per group, and a top-k helper. Groups are
//! lists of AudioSet display names; names a model does not have are skipped.

/// Group names in report order. `other` is every class in none of the lists.
pub const GROUPS: [&str; 5] = [
    "baby_child",
    "adult_speech",
    "music_tv",
    "door_knock",
    "other",
];

const BABY_CHILD: &[&str] = &[
    "Baby cry, infant cry",
    "Crying, sobbing",
    "Whimper",
    "Babbling",
    "Child speech, kid speaking",
    "Children shouting",
    "Baby laughter",
    "Children playing",
    "Child singing",
];

const ADULT_SPEECH: &[&str] = &[
    "Speech",
    "Male speech, man speaking",
    "Female speech, woman speaking",
    "Conversation",
    "Narration, monologue",
    "Shout",
    "Yell",
    "Screaming",
    "Laughter",
    "Hubbub, speech noise, speech babble",
];

const MUSIC_TV: &[&str] = &[
    "Music",
    "Musical instrument",
    "Singing",
    "Male singing",
    "Female singing",
    "Television",
    "Radio",
    "Pop music",
    "Hip hop music",
    "Rock music",
    "Classical music",
    "Electronic music",
    "Background music",
    "Theme music",
    "Soundtrack music",
    "Video game music",
    "Vocal music",
];

const DOOR_KNOCK: &[&str] = &[
    "Door",
    "Doorbell",
    "Sliding door",
    "Slam",
    "Knock",
    "Tap",
    "Thump, thud",
    "Cupboard open or close",
    "Drawer open or close",
    "Walk, footsteps",
];

fn lists() -> [&'static [&'static str]; 4] {
    [BABY_CHILD, ADULT_SPEECH, MUSIC_TV, DOOR_KNOCK]
}

/// Class display names of a label csv (`index,mid,display_name`, the name optionally quoted, one
/// header line).
pub fn parse_labels(csv: &str) -> Vec<String> {
    csv.lines()
        .skip(1)
        .filter_map(|l| l.splitn(3, ',').nth(2))
        .map(|n| n.trim().trim_matches('"').to_string())
        .collect()
}

/// Which group (index into [`GROUPS`]) a class belongs to.
pub fn group_of(label: &str) -> usize {
    lists()
        .iter()
        .position(|l| l.contains(&label))
        .unwrap_or(GROUPS.len() - 1)
}

/// Maximum class score per group, in [`GROUPS`] order. `labels` and `scores` run in parallel.
pub fn group_max<S: AsRef<str>>(labels: &[S], scores: &[f32]) -> [f32; 5] {
    let mut out = [0.0f32; 5];
    for (l, s) in labels.iter().zip(scores) {
        let g = group_of(l.as_ref());
        out[g] = out[g].max(*s);
    }
    out
}

/// The `k` highest scores as `(class index, score)`, best first.
pub fn top_k(scores: &[f32], k: usize) -> Vec<(usize, f32)> {
    let mut idx: Vec<usize> = (0..scores.len()).collect();
    idx.sort_by(|&a, &b| scores[b].total_cmp(&scores[a]));
    idx.into_iter().take(k).map(|i| (i, scores[i])).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_labels_keeps_quoted_names_with_commas() {
        let csv = "index,mid,display_name\n0,/m/09x0r,Speech\n23,/t/dd,\"Baby cry, infant cry\"\n";
        assert_eq!(parse_labels(csv), vec!["Speech", "Baby cry, infant cry"]);
    }

    #[test]
    fn group_lists_do_not_overlap() {
        // The lists must not overlap, or a class would silently count for the first group only.
        let all: Vec<&str> = lists().iter().flat_map(|l| l.iter().copied()).collect();
        let mut sorted = all.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(all.len(), sorted.len());
    }

    #[test]
    fn group_max_takes_the_best_class_of_each_group() {
        let labels = ["Baby cry, infant cry", "Whimper", "Speech", "Dog", "Door"];
        let scores = [0.2, 0.6, 0.1, 0.9, 0.3];
        let g = group_max(&labels, &scores);
        assert_eq!(g, [0.6, 0.1, 0.0, 0.3, 0.9]);
    }

    #[test]
    fn top_k_is_sorted_and_bounded() {
        assert_eq!(top_k(&[0.1, 0.9, 0.5], 2), vec![(1, 0.9), (2, 0.5)]);
        assert_eq!(top_k(&[0.1], 10).len(), 1);
    }
}
