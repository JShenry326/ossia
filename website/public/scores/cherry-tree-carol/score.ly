\version "2.27.6"
% Christmas Carols (1922) · The Cherry Tree Carol
% https://www.gutenberg.org/files/72492/72492-h/images/cherrytree.jpg
% The flute carries the printed tune over a new guitar accompaniment in triple time, with chord symbols.
\header {
  title = "樱桃树颂歌"
  subtitle = "The Cherry Tree Carol"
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
  \key g \major \time 3/4 \partial 4 \tempo 4 = 80
  g'4\mp | g'4. fis'8 e' g' | fis'( e') d'4 b' | \break
  c''4 b' a'8 c'' | b'4 r b' | \break
  a'4 a' g'8( b') | a'( fis') d'4 g'8( b') | \break
  a'4( g'8) fis' e' fis' | g'2 \bar "|."
}
harmonies = \chordmode {
  \partial 4 g4 e2.:m d2 g4 c2 d4:7 g2. d2:7 g4 d2 g4 d2.:7 g2
}
guitar = {
  \time 3/4 \partial 4 g,8\6 d\4 |
  e,8\6 b,\5 e\4 g\3 b\2 g\3 | d\4 a\3 d'\2 a\3 g,\6 b\2 |
  c\5 e\4 g\3 e'\1 d\4 c'\2 | g,\6 d\4 g\3 b\2 d'\2 b\2 |
  d\4 a\3 c'\2 fis'\1 g,\6 b\2 | d\4 a\3 d'\2 a\3 g,\6 b\2 |
  d\4 a\3 c'\2 fis'\1 c'\2 a\3 | <g,\6 d\4 g\3 b\2 g'\1>2 \bar "|."
}
\score {
  <<
    \new ChordNames { \harmonies }
    \new Staff \with { midiInstrument = "flute" } { \tune }
    \new TabStaff \with { midiInstrument = "acoustic guitar (steel)" } { \guitar }
  >>
  \layout { }
  \midi { }
}
