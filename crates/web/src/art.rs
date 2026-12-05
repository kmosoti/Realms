//! Trusted cover artwork, matching the four prototype motifs.
//! The enclosing element supplies the artwork color through `currentColor`.

pub fn cover(index: u8) -> &'static str {
    match index {
        0 => {
            r#"<svg viewBox="0 0 300 180" class="cover-art" aria-hidden="true"><path d="M45 40 L150 90" stroke="currentColor" stroke-opacity=".55" stroke-width="1.6"/><path d="M150 40 L150 90" stroke="currentColor" stroke-opacity=".55" stroke-width="1.6"/><path d="M255 40 L150 90" stroke="currentColor" stroke-opacity=".55" stroke-width="1.6"/><path d="M45 140 L150 90" stroke="currentColor" stroke-opacity=".55" stroke-width="1.6"/><path d="M150 140 L150 90" stroke="currentColor" stroke-opacity=".55" stroke-width="1.6"/><path d="M255 140 L150 90" stroke="currentColor" stroke-opacity=".55" stroke-width="1.6"/><circle cx="45" cy="40" r="6.5" fill="currentColor"/><circle cx="150" cy="40" r="6.5" fill="currentColor"/><circle cx="255" cy="40" r="6.5" fill="currentColor"/><circle cx="45" cy="140" r="6.5" fill="currentColor"/><circle cx="150" cy="140" r="6.5" fill="currentColor"/><circle cx="255" cy="140" r="6.5" fill="currentColor"/><circle cx="150" cy="90" r="6.5" fill="currentColor"/></svg>"#
        }
        1 => {
            r#"<svg viewBox="0 0 300 180" class="cover-art" aria-hidden="true"><path d="M24 32 C115 -5 150 5 167 35 S225 65 276 35" fill="none" stroke="currentColor" stroke-opacity=".65" stroke-width="1.5"/><path d="M24 51 C115 14 150 24 167 54 S225 84 276 54" fill="none" stroke="currentColor" stroke-opacity=".65" stroke-width="1.5"/><path d="M24 70 C115 33 150 43 167 73 S225 103 276 73" fill="none" stroke="currentColor" stroke-opacity=".65" stroke-width="1.5"/><path d="M24 89 C115 52 150 62 167 92 S225 122 276 92" fill="none" stroke="currentColor" stroke-opacity=".65" stroke-width="1.5"/><path d="M24 108 C115 71 150 81 167 111 S225 141 276 111" fill="none" stroke="currentColor" stroke-opacity=".65" stroke-width="1.5"/><path d="M24 127 C115 90 150 100 167 130 S225 160 276 130" fill="none" stroke="currentColor" stroke-opacity=".65" stroke-width="1.5"/><path d="M24 146 C115 109 150 119 167 149 S225 179 276 149" fill="none" stroke="currentColor" stroke-opacity=".65" stroke-width="1.5"/></svg>"#
        }
        2 => {
            r#"<svg viewBox="0 0 300 180" class="cover-art" aria-hidden="true"><path d="M150 15 L256 52 L150 89 L44 52 Z" fill="none" stroke="currentColor" stroke-opacity=".7" stroke-width="1.6"/><path d="M150 36 L256 73 L150 110 L44 73 Z" fill="none" stroke="currentColor" stroke-opacity=".7" stroke-width="1.6"/><path d="M150 57 L256 94 L150 131 L44 94 Z" fill="none" stroke="currentColor" stroke-opacity=".7" stroke-width="1.6"/><path d="M150 78 L256 115 L150 152 L44 115 Z" fill="none" stroke="currentColor" stroke-opacity=".7" stroke-width="1.6"/><path d="M150 99 L256 136 L150 173 L44 136 Z" fill="none" stroke="currentColor" stroke-opacity=".7" stroke-width="1.6"/></svg>"#
        }
        3 => {
            r#"<svg viewBox="0 0 300 180" class="cover-art" aria-hidden="true"><ellipse cx="150" cy="90" rx="25" ry="11.5" transform="rotate(-28 150 90)" stroke="currentColor" fill="none" stroke-width="1.6"/><ellipse cx="150" cy="90" rx="50" ry="23" transform="rotate(-28 150 90)" stroke="currentColor" fill="none" stroke-width="1.6"/><ellipse cx="150" cy="90" rx="78" ry="35.88" transform="rotate(-28 150 90)" stroke="currentColor" fill="none" stroke-width="1.6"/><ellipse cx="150" cy="90" rx="106" ry="48.76" transform="rotate(-28 150 90)" stroke="currentColor" fill="none" stroke-width="1.6"/><circle cx="150" cy="90" r="12" fill="currentColor"/><circle cx="231" cy="39" r="7" fill="currentColor"/></svg>"#
        }
        _ => cover(3),
    }
}
