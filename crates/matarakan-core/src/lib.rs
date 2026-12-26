//! Pure-Rust catalog, watchlist, and Momo Assembly logic for the @MataraKan landing page.

pub const CHANNEL_NAME: &str = "Matara Kan";
pub const HANDLE: &str = "@MataraKan";
pub const TAGLINE: &str = "The World's Most Resilient VTuber 🪳🤍";
pub const CHANNEL_ID: &str = "UCxx2uRmAwkhb3QJMfLssgsw";
pub const CHANNEL_URL: &str = "https://youtube.com/@matarakan";
pub const PLUS_URL: &str = "https://www.youtube.com/@MataraKanPlus";
pub const TWITCH_URL: &str = "https://www.twitch.tv/matarakan";
pub const TWITTER_URL: &str = "https://twitter.com/MataraKan";
pub const DISCORD_URL: &str = "https://discord.gg/matara";
pub const MERCH_URL: &str = "https://www.matarakan.shop/";
pub const INSTAGRAM_URL: &str = "https://www.instagram.com/matara_kan";
pub const TIKTOK_URL: &str = "https://www.tiktok.com/@matara_kan";

pub const CATEGORIES: &[&str] = &[
    "All",
    "Hagmas & Streams",
    "WrestleTuber & Collabs",
    "Highlights & Shorts",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoEntry {
    pub id: u32,
    pub video_id: &'static str,
    pub title: &'static str,
    pub category: &'static str,
    pub published: &'static str,
    pub duration_mins: u32,
    pub summary: &'static str,
}

pub const VIDEOS: &[VideoEntry] = &[
    VideoEntry {
        id: 1,
        video_id: "VdW889rbWJ4",
        title: "MERRY HAGMAS!!! MOMO ASSEMBLY STREAM for momos who need a place during XMAS :D",
        category: "Hagmas & Streams",
        published: "2026-12-26",
        duration_mins: 469,
        summary: "Cozy 7+ hour Momo Assembly holiday stream for the whole community.",
    },
    VideoEntry {
        id: 2,
        video_id: "gXFrmZRiLxg",
        title: "HAGMAS EVE!!! TRYING TO BEAT EXTREME AI :)",
        category: "Hagmas & Streams",
        published: "2026-12-25",
        duration_mins: 396,
        summary: "Hagmas Eve RTS marathon taking on Extreme AI.",
    },
    VideoEntry {
        id: 3,
        video_id: "0bDizVDmE5k",
        title: "TALKING ABOUT WRESTLETUBER 2026 and preparing for RTS/HAG mas!!!",
        category: "Hagmas & Streams",
        published: "2026-12-22",
        duration_mins: 136,
        summary: "WrestleTuber 2026 breakdown and holiday RTS stream prep.",
    },
    VideoEntry {
        id: 4,
        video_id: "Fv34xOhdkXQ",
        title: "LATE NIGHT STREAM! Making my wrestletuber + making promos with @ClioAite",
        category: "WrestleTuber & Collabs",
        published: "2026-12-19",
        duration_mins: 285,
        summary: "Late-night WrestleTuber character creation and promos with @ClioAite.",
    },
    VideoEntry {
        id: 5,
        video_id: "XfFJlzhpBns",
        title: "Matara Roasts EVERY VTuber for WrestleTuber 2026 😭",
        category: "WrestleTuber & Collabs",
        published: "2026-12-19",
        duration_mins: 16,
        summary: "Unfiltered WrestleTuber 2026 promo roasts across the roster.",
    },
    VideoEntry {
        id: 6,
        video_id: "IhpZ8To-oB0",
        title: "Matara & Crelly Arguing Didn't Let Snuffy Interview 😭",
        category: "WrestleTuber & Collabs",
        published: "2026-12-24",
        duration_mins: 33,
        summary: "Chaotic collab banter with Crelly and Snuffy.",
    },
    VideoEntry {
        id: 7,
        video_id: "t2RN7vWkXZU",
        title: "How Matara Asked Mint For Cigarettes and Got REJECTED 😭",
        category: "Highlights & Shorts",
        published: "2026-12-26",
        duration_mins: 14,
        summary: "Hilarious highlight clip featuring Mint Fantôme.",
    },
    VideoEntry {
        id: 8,
        video_id: "OAS92qpBbec",
        title: "Matara Reacts to \"christmas vines to get you in the spirit\" 👀",
        category: "Highlights & Shorts",
        published: "2026-12-25",
        duration_mins: 41,
        summary: "Holiday vine reaction session with chat.",
    },
    VideoEntry {
        id: 9,
        video_id: "7ETTkGShi_Q",
        title: "This FEUD Didn't End Well...",
        category: "Highlights & Shorts",
        published: "2026-12-22",
        duration_mins: 1,
        summary: "Quick Short capturing a dramatic VTuber feud moment.",
    },
];

pub const DIRECTIVES: &[&str] = &[
    "Momo Assembly Check: queue up a 6-hour Hagmas VOD and hydrate alongside chat 🪳",
    "Resilience Protocol: survive any Extreme AI RTS match without losing your cool 🤍",
    "WrestleTuber Prep: cut your best 30-second promo and hype up the bracket 🏆",
    "Momos Discord Ping: drop by discord.gg/matara and share your favorite stream clip 💬",
    "Second Channel Dive: catch bonus VODs and extras over on @MataraKanPlus ▶️",
    "Merch Orbit: browse official space-roach drops at matarakan.shop 🛍️",
    "Twitch Live Check: tune into twitch.tv/matarakan for late-night yaps and RTS runs 📺",
    "Multilingual Flex: greet a fellow Momo in English, French, Russian, or Ukrainian ✨",
];

/// Filters videos by category ("All" or empty returns all) and case-insensitive substring query.
pub fn filter_videos(category: &str, query: &str) -> Vec<&'static VideoEntry> {
    let q = query.trim().to_ascii_lowercase();
    VIDEOS
        .iter()
        .filter(|v| {
            let cat_ok = category.is_empty()
                || category.eq_ignore_ascii_case("all")
                || v.category.eq_ignore_ascii_case(category);
            if !cat_ok {
                return false;
            }
            if q.is_empty() {
                return true;
            }
            v.title.to_ascii_lowercase().contains(&q)
                || v.category.to_ascii_lowercase().contains(&q)
                || v.summary.to_ascii_lowercase().contains(&q)
        })
        .collect()
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Returns a JSON array of matching videos.
pub fn videos_json(category: &str, query: &str) -> String {
    let rows: Vec<String> = filter_videos(category, query)
        .iter()
        .map(|v| {
            format!(
                "{{\"id\":{},\"video_id\":\"{}\",\"title\":\"{}\",\"category\":\"{}\",\"published\":\"{}\",\"duration_mins\":{},\"summary\":\"{}\"}}",
                v.id,
                esc(v.video_id),
                esc(v.title),
                esc(v.category),
                esc(v.published),
                v.duration_mins,
                esc(v.summary)
            )
        })
        .collect();
    format!("[{}]", rows.join(","))
}

/// Deduplicates valid video IDs from a comma-separated string and sums their durations.
pub fn watchlist_summary(ids_csv: &str) -> (usize, u32) {
    let mut seen: Vec<u32> = Vec::new();
    let mut total_mins: u32 = 0;

    for part in ids_csv.split(',') {
        if let Ok(id) = part.trim().parse::<u32>() {
            if !seen.contains(&id) {
                if let Some(video) = VIDEOS.iter().find(|v| v.id == id) {
                    seen.push(id);
                    total_mins += video.duration_mins;
                }
            }
        }
    }
    (seen.len(), total_mins)
}

/// Returns `{"count":N,"total_mins":M}` for the given comma-separated watchlist IDs.
pub fn watchlist_summary_json(ids_csv: &str) -> String {
    let (count, total_mins) = watchlist_summary(ids_csv);
    format!("{{\"count\":{count},\"total_mins\":{total_mins}}}")
}

/// Deterministically selects a Momo Assembly directive for the given seed.
pub fn momo_directive(seed: u32) -> &'static str {
    DIRECTIVES[(seed as usize) % DIRECTIVES.len()]
}

/// Returns the category filter list as a JSON array.
pub fn categories_json() -> String {
    let rows: Vec<String> = CATEGORIES
        .iter()
        .map(|c| format!("\"{}\"", esc(c)))
        .collect();
    format!("[{}]", rows.join(","))
}

/// Maps viewport width in CSS pixels to a responsive screen tier.
pub fn viewport_tier(width: u32) -> &'static str {
    match width {
        0..=379 => "xs",
        380..=767 => "mobile",
        768..=1023 => "tablet",
        1024..=1599 => "desktop",
        _ => "ultrawide",
    }
}

/// Returns channel and social metadata as JSON.
pub fn channel_meta_json() -> String {
    format!(
        "{{\"name\":\"{}\",\"handle\":\"{}\",\"tagline\":\"{}\",\"channel_id\":\"{}\",\"youtube\":\"{}\",\"plus\":\"{}\",\"twitch\":\"{}\",\"twitter\":\"{}\",\"discord\":\"{}\",\"merch\":\"{}\",\"instagram\":\"{}\",\"tiktok\":\"{}\"}}",
        esc(CHANNEL_NAME),
        esc(HANDLE),
        esc(TAGLINE),
        esc(CHANNEL_ID),
        esc(CHANNEL_URL),
        esc(PLUS_URL),
        esc(TWITCH_URL),
        esc(TWITTER_URL),
        esc(DISCORD_URL),
        esc(MERCH_URL),
        esc(INSTAGRAM_URL),
        esc(TIKTOK_URL)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_videos_returned_for_all_or_empty() {
        assert_eq!(filter_videos("All", "").len(), VIDEOS.len());
        assert_eq!(filter_videos("", "").len(), VIDEOS.len());
    }

    #[test]
    fn category_and_search_filter_case_insensitive() {
        assert_eq!(filter_videos("hagmas & streams", "").len(), 3);
        assert_eq!(filter_videos("WRESTLETUBER & COLLABS", "").len(), 3);
        assert_eq!(filter_videos("Highlights & Shorts", "").len(), 3);
        assert_eq!(filter_videos("All", "extreme").len(), 1);
        assert_eq!(filter_videos("WrestleTuber & Collabs", "snuffy").len(), 1);
        assert!(filter_videos("Highlights & Shorts", "extreme").is_empty());
    }

    #[test]
    fn video_ids_are_unique() {
        for v in VIDEOS {
            assert_eq!(VIDEOS.iter().filter(|x| x.id == v.id).count(), 1);
            assert_eq!(
                VIDEOS.iter().filter(|x| x.video_id == v.video_id).count(),
                1
            );
        }
    }

    #[test]
    fn watchlist_deduplicates_and_sums_minutes() {
        // ID 1 (469m) + ID 9 (1m), duplicate 1 ignored, invalid 999 & "bad" ignored
        assert_eq!(watchlist_summary("1, 9, 1, 999, bad"), (2, 470));
        assert_eq!(watchlist_summary(""), (0, 0));
        assert_eq!(
            watchlist_summary_json("5,9"),
            "{\"count\":2,\"total_mins\":17}"
        );
    }

    #[test]
    fn videos_json_is_valid_shape_and_escaped() {
        let j = videos_json("Highlights & Shorts", "christmas vines");
        assert!(j.starts_with('[') && j.ends_with(']'));
        assert!(j.contains("\"video_id\":\"OAS92qpBbec\""));
        assert!(j.contains("\\\"christmas vines to get you in the spirit\\\""));
        assert_eq!(videos_json("Unknown", ""), "[]");
    }

    #[test]
    fn momo_directive_wraps_deterministically() {
        assert_eq!(momo_directive(0), DIRECTIVES[0]);
        assert_eq!(momo_directive(DIRECTIVES.len() as u32), DIRECTIVES[0]);
        assert_eq!(momo_directive(3), DIRECTIVES[3]);
    }

    #[test]
    fn channel_metadata_urls_are_verified() {
        let meta = channel_meta_json();
        assert!(meta.contains("@MataraKan"));
        assert!(meta.contains("UCxx2uRmAwkhb3QJMfLssgsw"));
        assert!(CHANNEL_URL.starts_with("https://youtube.com/@matarakan"));
        assert!(PLUS_URL.contains("@MataraKanPlus"));
        assert!(TWITCH_URL.contains("twitch.tv/matarakan"));
        assert!(TWITTER_URL.contains("twitter.com/MataraKan"));
        assert!(DISCORD_URL.contains("discord.gg/matara"));
        assert!(MERCH_URL.contains("matarakan.shop"));
    }

    #[test]
    fn categories_and_viewport_tiers_work() {
        let cats = categories_json();
        assert!(cats.starts_with('[') && cats.contains("Hagmas & Streams"));
        assert_eq!(viewport_tier(320), "xs");
        assert_eq!(viewport_tier(390), "mobile");
        assert_eq!(viewport_tier(768), "tablet");
        assert_eq!(viewport_tier(1440), "desktop");
        assert_eq!(viewport_tier(2560), "ultrawide");
    }
}
