% ossia:notation=jianpu
\version "2.27.6"
% The Baby’s Opera (1877) · My Pretty Maid
% https://www.gutenberg.org/files/25418/25418-h/images/myprettymaidmusic.jpg
% The violin plays the question and answer phrases. The cello outlines the printed accompaniment in single notes.
\header {
  title = "美丽的姑娘"
  subtitle = "My Pretty Maid"
  composer = "Traditional"
  copyright = "Engraved with Ossia · https://ossia.apporz.com"
  tagline = ##f
}
#(set-global-staff-size 19)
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
    \new Staff \with { instrumentName = "Vln." midiInstrument = "violin" } {
      \clef treble \key g \major \override Staff.TimeSignature.extra-offset = #'(0.8 . 0) \time 6/8 \tempo 4. = 62
      g'8. a'16 g'8 b'4 b'8 | a'8. g'16 a'8 g'4. | b'8. c''16 b'8 d''4 d''8 | \break
      c''8. b'16 c''8 b'4 g'8 | g'8. fis'16 g'8 b'4 g'8 | fis'4 g'8 a'4. | \break
      g'4 a'8 b'4. | a'4 b'8 c''4 c''8 | \break
      d''8 g' a' b'8( d''8.) c''16 | b'4 a'8 g'4. \bar "|."
    }
    \new Staff \with { instrumentName = "Vc." midiInstrument = "cello" } {
      \clef bass \key g \major \override Staff.TimeSignature.extra-offset = #'(0.8 . 0) \time 6/8
      g8 b d' g b d' | fis a d' g b d' | g b d' g b d' |
      fis a d' g b d' | b d' b g b g | d fis a d a fis |
      g b d' g b d' | fis a d' fis a d' |
      g b c' d' b a | g d fis g4. \bar "|."
    }
  >>
  \layout { }
  \midi { }
}
