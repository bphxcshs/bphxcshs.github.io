use leptos::prelude::*;

use crate::model::members::{COLUMNS, MEMBERS, Size, Tile, Tone};

fn size_class(size: Size) -> &'static str {
    match size {
        Size::Short => "member-tile--short",
        Size::Medium => "member-tile--medium",
        Size::Tall => "member-tile--tall",
    }
}

fn tone_class(tone: Tone) -> &'static str {
    match tone {
        Tone::Paper => "note-tile--paper",
        Tone::Sage => "note-tile--sage",
        Tone::Mauve => "note-tile--mauve",
        Tone::Ink => "note-tile--ink",
    }
}

#[component]
pub fn Members() -> impl IntoView {
    view! {
        <section id="members" class="members">
            <div class="members-pin">
                <div class="wrap">
                    <header class="section-head">
                        <h2>"Members"</h2>
                        <p>"Sixteen members, four officers, and Ms. Yoo. Scroll to meet them — click a portrait to read what they have to say."</p>
                    </header>
                </div>

                <div class="bento wrap" data-bento>
                    {COLUMNS
                        .iter()
                        .enumerate()
                        .map(|(column_index, column)| {
                            view! {
                                <div
                                    class="bento-col"
                                    data-bento-col
                                    data-dir=if column_index % 2 == 0 { "1" } else { "-1" }
                                >
                                    {column
                                        .iter()
                                        .map(|tile| match *tile {
                                            Tile::Portrait { index, size } => {
                                                let member = MEMBERS[index];
                                                let meta = if member.role == "Member" {
                                                    member.year.to_string()
                                                } else {
                                                    format!("{} · {}", member.role, member.year)
                                                };
                                                view! {
                                                    <article
                                                        class=format!("member-tile {}", size_class(size))
                                                        data-member
                                                        data-index=index
                                                        tabindex="0"
                                                        role="button"
                                                        aria-expanded="false"
                                                        aria-label=format!("About {}", member.name)
                                                    >
                                                        <img
                                                            src=member.image
                                                            alt=""
                                                            loading="lazy"
                                                            decoding="async"
                                                            width="900"
                                                            height="1200"
                                                        />
                                                        <div class="member-plate">
                                                            <h3>{member.name}</h3>
                                                            <p>{meta.clone()}</p>
                                                        </div>
                                                        <div class="member-bio">
                                                            <p class="member-bio-kicker">
                                                                <span>{member.name}</span>
                                                                <span>{meta}</span>
                                                            </p>
                                                            <p class="member-bio-text">{member.bio}</p>
                                                            <p class="member-bio-hint">"Click to close"</p>
                                                        </div>
                                                    </article>
                                                }
                                                    .into_any()
                                            }
                                            Tile::Stat { value, label, tone } => {
                                                view! {
                                                    <article class=format!("note-tile note-tile--stat {}", tone_class(tone))>
                                                        <p class="stat-value">{value}</p>
                                                        <p class="stat-label">{label}</p>
                                                    </article>
                                                }
                                                    .into_any()
                                            }
                                            Tile::Note { heading, body, name, role, tone } => {
                                                view! {
                                                    <article class=format!("note-tile note-tile--quote {}", tone_class(tone))>
                                                        <p class="note-kicker">{heading}</p>
                                                        <blockquote>{body}</blockquote>
                                                        <p class="note-attr">
                                                            <span>{name}</span>
                                                            <span>{role}</span>
                                                        </p>
                                                    </article>
                                                }
                                                    .into_any()
                                            }
                                        })
                                        .collect_view()}
                                </div>
                            }
                        })
                        .collect_view()}
                </div>
            </div>
        </section>
    }
}
