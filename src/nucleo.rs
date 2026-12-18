//! Chess core: puzzle accuracy, rating gap and weekly time split
//! between tactics, openings, endgames and reviewed games.
#[derive(Clone, Copy, Debug)]
pub struct Input { pub rating: f64, pub target: f64, pub minutes_day: f64, pub days_week: f64, pub puzzles_attempted: f64, pub puzzles_solved: f64 }
#[derive(Clone, Debug)]
pub struct Report {
    pub weekly_min: f64, pub accuracy: f64, pub gap: f64, pub weeks_est: f64,
    pub tactics: f64, pub openings: f64, pub endgame: f64, pub games: f64,
    pub recommendation: &'static str,
}
pub fn build(inp: Input) -> Report {
    let rating = inp.rating.clamp(100.0, 3200.0);
    let target = inp.target.clamp(100.0, 3200.0);
    let weekly_min = inp.minutes_day.clamp(0.0, 600.0) * inp.days_week.clamp(0.0, 7.0);
    let attempted = inp.puzzles_attempted.clamp(0.0, 100000.0);
    let solved = inp.puzzles_solved.clamp(0.0, attempted.max(0.0));
    let accuracy = if attempted > 0.0 { solved / attempted * 100.0 } else { 0.0 };
    let gap = (target - rating).max(0.0);
    let tactics_share: f64 = if accuracy < 55.0 { 0.50 } else if accuracy < 75.0 { 0.44 } else { 0.36 };
    let endgame_share = if rating >= 1600.0 { 0.25 } else { 0.20 };
    let openings_share = 0.20;
    let games_share = (1.0 - tactics_share - endgame_share - openings_share).max(0.0);
    let weeks_est = if gap <= 0.0 { 0.0 } else { (gap / ((weekly_min / 60.0) * 6.0).max(1.0)).ceil() };
    let recommendation = if accuracy < 50.0 && attempted > 0.0 { "raise_accuracy" }
        else if rating >= 1800.0 { "endgame_focus" }
        else if accuracy < 70.0 { "tactics_first" } else { "balanced_plan" };
    Report { weekly_min, accuracy, gap, weeks_est,
        tactics: weekly_min * tactics_share, openings: weekly_min * openings_share,
        endgame: weekly_min * endgame_share, games: weekly_min * games_share, recommendation }
}
pub fn demo_input() -> Input { Input { rating: 1450.0, target: 1700.0, minutes_day: 45.0, days_week: 5.0, puzzles_attempted: 120.0, puzzles_solved: 78.0 } }
fn num_after(text: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = text.find(&pat)? + pat.len();
    let rest = &text[i..];
    let colon = rest.find(':')?;
    let s = rest[colon + 1..].trim_start();
    let end = s.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).unwrap_or(s.len());
    s[..end].parse::<f64>().ok()
}
pub fn parse_input(text: &str) -> Input {
    let d = demo_input();
    Input {
        rating: num_after(text, "rating").unwrap_or(d.rating),
        target: num_after(text, "target").unwrap_or(d.target),
        minutes_day: num_after(text, "minutes_day").unwrap_or(d.minutes_day),
        days_week: num_after(text, "days_week").unwrap_or(d.days_week),
        puzzles_attempted: num_after(text, "puzzles_attempted").unwrap_or(d.puzzles_attempted),
        puzzles_solved: num_after(text, "puzzles_solved").unwrap_or(d.puzzles_solved),
    }
}
pub fn report_json(r: &Report) -> String {
    format!(
        "{{\"metrics\":[{{\"k\":\"weekly_min\",\"v\":\"{:.0} min\"}},{{\"k\":\"accuracy\",\"v\":\"{:.0}%\"}},{{\"k\":\"gap\",\"v\":\"{:.0}\"}},{{\"k\":\"weeks_est\",\"v\":\"{:.0}\"}}],\"rows\":[{{\"k\":\"tactics_min\",\"v\":\"{:.0} min\"}},{{\"k\":\"openings_min\",\"v\":\"{:.0} min\"}},{{\"k\":\"endgame_min\",\"v\":\"{:.0} min\"}},{{\"k\":\"games_min\",\"v\":\"{:.0} min\"}},{{\"k\":\"recommendation\",\"v\":\"@rec_{}\"}}],\"hero\":{{\"values\":[{:.0},{:.0},{:.0},{:.0}],\"labels\":[\"Tactics\",\"Openings\",\"Endgames\",\"Games\"]}}}}",
        r.weekly_min, r.accuracy, r.gap, r.weeks_est, r.tactics, r.openings, r.endgame, r.games,
        r.recommendation, r.tactics, r.openings, r.endgame, r.games)
}
pub fn demo_json() -> String { report_json(&build(demo_input())) }
