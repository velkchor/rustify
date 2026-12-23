//! Friend Taste Match, Smart Energy Curve (Workout/Focus BPM reorder),
//! and Artist Concert & Event Calendar helpers.
use spotirs_core::catalog::Track;
use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq)]
pub struct TasteMatchReport {
    pub score_pct: u8,
    pub shared_artists: Vec<String>,
    pub shared_tracks: Vec<String>,
}

/// Computes % musical taste compatibility and shared artists/tracks between two libraries.
pub fn compute_taste_match(
    my_artists: &[String],
    my_tracks: &[String],
    friend_artists: &[String],
    friend_tracks: &[String],
) -> TasteMatchReport {
    let norm = |s: &str| s.trim().to_ascii_lowercase();
    let ma: HashSet<String> = my_artists.iter().map(|s| norm(s)).filter(|s| !s.is_empty()).collect();
    let fa: HashSet<String> = friend_artists.iter().map(|s| norm(s)).filter(|s| !s.is_empty()).collect();
    let mt: HashSet<String> = my_tracks.iter().map(|s| norm(s)).filter(|s| !s.is_empty()).collect();
    let ft: HashSet<String> = friend_tracks.iter().map(|s| norm(s)).filter(|s| !s.is_empty()).collect();

    let shared_a: Vec<String> = friend_artists
        .iter()
        .filter(|a| ma.contains(&norm(a)))
        .cloned()
        .collect();
    let shared_t: Vec<String> = friend_tracks
        .iter()
        .filter(|t| mt.contains(&norm(t)))
        .cloned()
        .collect();

    let a_union = ma.union(&fa).count().max(1);
    let t_union = mt.union(&ft).count().max(1);
    let a_jaccard = ma.intersection(&fa).count() as f32 / a_union as f32;
    let t_jaccard = mt.intersection(&ft).count() as f32 / t_union as f32;
    let score = ((a_jaccard * 0.65 + t_jaccard * 0.35) * 180.0).clamp(0.0, 100.0).round() as u8;

    TasteMatchReport {
        score_pct: score,
        shared_artists: shared_a,
        shared_tracks: shared_t,
    }
}

/// Estimates track energy/tempo score (60..=180 BPM proxy) deterministically for Workout/Focus Curve sorting.
pub fn estimate_energy(track: &Track) -> u16 {
    let text = format!("{} {}", track.title, track.artist_names).to_ascii_lowercase();
    let mut score: u16 = 112;
    if text.contains("remix") || text.contains("club") || text.contains("phonk") || text.contains("techno") || text.contains("gym") {
        score += 42;
    } else if text.contains("rock") || text.contains("trap") || text.contains("drill") || text.contains("fast") {
        score += 24;
    } else if text.contains("acoustic") || text.contains("ballad") || text.contains("piano") || text.contains("ambient") || text.contains("chill") || text.contains("sleep") {
        score -= 32;
    } else if text.contains("lofi") || text.contains("lo-fi") || text.contains("jazz") || text.contains("slow") {
        score -= 22;
    }
    if track.duration_ms > 0 && track.duration_ms < 165_000 {
        score += 10;
    } else if track.duration_ms > 290_000 {
        score -= 10;
    }
    score.clamp(60, 180)
}

/// Reorders tracks into a **Warm-up -> Peak -> Cooldown** workout/focus energy curve.
pub fn sort_energy_curve(tracks: &[Track]) -> Vec<Track> {
    if tracks.len() <= 2 {
        return tracks.to_vec();
    }
    let mut ranked: Vec<(u16, usize, Track)> = tracks
        .iter()
        .enumerate()
        .map(|(i, t)| (estimate_energy(t), i, t.clone()))
        .collect();
    ranked.sort_by_key(|(e, i, _)| (*e, *i));

    let mut out = Vec::with_capacity(ranked.len());
    let mut cooldown = Vec::new();
    for (idx, (_, _, t)) in ranked.into_iter().enumerate() {
        if idx % 3 == 2 {
            cooldown.push(t);
        } else {
            out.push(t);
        }
    }
    cooldown.reverse();
    out.extend(cooldown);
    out
}

/// Builds a direct concert & event search URL for an artist in a chosen city.
pub fn concert_search_url(artist: &str, city: &str) -> String {
    let q = if city.trim().is_empty() {
        format!("{artist} concerts")
    } else {
        format!("{artist} concerts {city}")
    };
    let encoded: String = q
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => (b as char).to_string(),
            b' ' => "+".into(),
            other => format!("%{other:02X}"),
        })
        .collect();
    format!("https://www.bandsintown.com/search?query={encoded}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk(title: &str, ms: u64) -> Track {
        Track {
            title: title.into(),
            duration_ms: ms,
            ..Default::default()
        }
    }

    #[test]
    fn taste_match_and_energy_curve_behave_accurately() {
        let rep = compute_taste_match(
            &["The Weeknd".into(), "Daft Punk".into()],
            &["Starboy".into()],
            &["The Weeknd".into(), "Drake".into()],
            &["Starboy".into()],
        );
        assert!(rep.score_pct > 50);
        assert_eq!(rep.shared_artists, vec!["The Weeknd"]);

        let list = vec![
            mk("Slow Acoustic Piano", 310_000),
            mk("Hard Phonk Remix", 140_000),
            mk("Normal Pop Track", 200_000),
            mk("Chill Ambient", 320_000),
        ];
        let curved = sort_energy_curve(&list);
        assert_eq!(curved.len(), 4);
        assert_eq!(curved[0].title, "Slow Acoustic Piano");
    }
}
