\version "2.27.6"
% The Baby’s Opera (1877) · The Jolly Miller
% https://www.gutenberg.org/files/25418/25418-h/images/jollymiller.jpg
% The flute plays the A minor air while the cello alternates broken chords with bass leaps.
\header {
  title = "快乐的磨坊主"
  subtitle = "The Jolly Miller"
  composer = "Traditional"
  copyright = "Engraved with Ossia · https://ossia.apporz.com"
  tagline = ##f
}
#(set-global-staff-size 18)
\paper {
  #(set-paper-size "a4")
  indent = 0
  top-margin = 15\mm
  bottom-margin = 16\mm
  left-margin = 15\mm
  right-margin = 15\mm
  ragged-last-bottom = ##f
  ragged-last = ##f
}
\score {
  \new StaffGroup <<
    \new Staff \with { instrumentName = "Fl." midiInstrument = "flute" } {
      \clef treble \key a \minor \time 6/8 \tempo 4. = 84
      \partial 8 e'8\mp | a'4 a'8 gis'4 e'8 | c''4 c''8 b'4 d''8 |
      c''4 a'8 b'4 gis'8 | a'4.~ a'4 e'8 | \break
      a'4 a'8 gis'4 e'8 | c''4 c''8 b'4 d''8 |
      c''4 a'8 b'4 gis'8 | a'4.~ a'4 c''16( d'') | \break
      e''4\mf e''8 e''4 c''8 | d''4 d''8 d''4 b'8 |
      c''4 a'8 d''4 c''8 | c''4.( b'4) e'8 | \break
      a'4 a'8 gis'8. fis'16 e'8 | c''4 c''8 b'4 d''8 |
      c''8. b'16 a'8 b'4 gis'8 | a'4.~ a'4 \bar "|."
    }
    \new Staff \with { instrumentName = "Vc." midiInstrument = "cello" } {
      \clef bass \key a \minor \time 6/8
      \partial 8 r8 | c8\p e a e gis b | e a c' e gis b |
      e a c' e b d' | a c' e' a4 r8 |
      c8 e a e gis b | e a c' e gis b |
      e a c' e b d' | a e c a,4 r8 |
      a4\mp e8 c4 e8 | g4 d8 b,4 d8 |
      a4 c'8 f4 a8 | g8 b d' b gis e |
      a, e a b, e b | c a c' e gis b |
      a e c' e gis b | a4. a,4 \bar "|."
    }
  >>
  \layout { }
  \midi { }
}
