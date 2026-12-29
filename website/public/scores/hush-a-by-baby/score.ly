\version "2.27.6"
% The Baby’s Opera (1877) · Hush-a-by Baby
% https://www.gutenberg.org/files/25418/25418-h/images/hushaby.jpg
% The tune is lowered an octave and paired with open bass strings and broken chords in standard notation and TAB.
\header {
  title = "摇篮曲"
  subtitle = "Hush-a-by Baby"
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
tune = {
  \key g \major \time 6/8 \tempo 4. = 52
  <g,\6 g\3>8.\p a16\3 g8\3 <d\4 b\2> g\3 b\2 |
  <fis,\6 a\3>8. g16\3 a8\3 <g,\6 g\3> d\4 g\3 | \break
  <g,\6 b\2>8. c'16\2 b8\2 <d\4 d'\2> g\3 d'\2 |
  <d\4 c'\2>8. b16\2 c'8\2 <g,\6 b\2> d\4 g\3 | \break
  <g,\6 g\3>8. a16\3 g8\3 <d\4 b\2> g\3 b\2 |
  <g,\6 g\3>8. a16\3 g8\3 <d\4 b\2> g\3 b\2 | \break
  <g,\6 d'\2>4 g8\3 <g,\6 b\2>4 a8\3 |
  <d\4 a\3>8 g\3 fis\4 <g,\6 d\4 g\3>4.\fermata \bar "|."
}
\score {
  \new StaffGroup <<
    \new Staff { \clef "treble_8" \omit StringNumber \tune }
    \new TabStaff { \tune }
  >>
  \layout { }
}
\score {
  \new Staff \with { midiInstrument = "acoustic guitar (nylon)" } { \tune }
  \midi { }
}
