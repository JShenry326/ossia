\version "2.26.0"
#(set-global-staff-size 21)
\paper {
  system-system-spacing.basic-distance = 23
  system-system-spacing.padding = 3
  ragged-last-bottom = ##t
}
\header { title = "A Light in the Window" subtitle = "for piano" tagline = ##f }
right = {
  \clef treble \key c \minor \time 4/4 \tempo "Andante, gently" 4 = 84
  es'4.\p( g'8 as'4 g'8 es' | c'4 es'8 g' as'2) |
  as'4( c''8 bes' as'4 g'8 es' | d'2. r4) |
  es'4( g'8 as' c''4. bes'8 | g'8 es'4 g'8 as'2) |
  f'4( as'8 g' es'4 d'8 c' | d'2. r4) | \break
  es'4.\mp( g'8 as'4 g'8 es' | c'4 es'8 g' c''2) |
  as'8\<( c''4 d''8 es''4 d''8 c'' | as'2 g'4 as'8 c'') |
  es''4( d''8 es'' g''4 es''8 c'' | as''2\mf g''4 es''8 c'') |
  d''4\>( c''8 as' g'4 es'8 d' | c'1\pp) \bar "|."
}
left = {
  \clef bass \key c \minor \time 4/4
  c,8 g, c es g4 es8 g, | as,4 es8 as c'4 es8 c' |
  f,8 c f as c'4 as8 f | g,4 d8 g b d' b g |
  c,8 g, c es g es c g, | as,4 es8 as c' es'4 c'8 |
  f,8 c f as c'4 as8 f | g,8 d g b d'4 b8 g |
  c,4 g,8 c es g4 es8 | es,8 bes, es g c'4 g8 es |
  f,4 c8 f as c'4 as8 | d,8 as, d f as4 f8 d |
  as,8 es as c' es'4 c'8 as | f,8 c f as c' as f c |
  g,4 d8 g b d'4 b8 | c,8 g, c es g4 c4 |
}
\score {
  <<
  \new ChordNames \with { \remove "Staff_performer" } \chordmode {
    c1:m as1 f1:m g1 | c1:m as1 f1:m g1 |
    c1:m c1:m/es f1:m d1:dim | as1 f1:m g1 c1:m |
  }
  \new PianoStaff <<
    \new Staff = "upper" \right
    \new Staff = "lower" \left
  >>
  >>
  \layout { }
  \midi { }
}
