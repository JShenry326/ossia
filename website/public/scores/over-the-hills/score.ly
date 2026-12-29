% ossia:notation=jianpu
\version "2.27.6"
% The Baby’s Opera (1877) · Over the Hills and Far Away
% https://www.gutenberg.org/files/25418/25418-h/images/overthehills.jpg
% The vocal line and refrain are set in Jianpu for solo flute in the original G major.
\header {
  title = "越过山丘去远方"
  subtitle = "Over the Hills and Far Away"
  composer = "Traditional"
  copyright = "Engraved with Ossia · https://ossia.apporz.com"
  tagline = ##f
}
#(set-global-staff-size 22)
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
  \new Staff \with { midiInstrument = "flute" } {
    \key g \major \time 4/4 \tempo 4 = 104
    g'8( a') b'( a') g'( a') b'( a') | g'4 e' e'4. d'8 | \break
    g'8( a') b'( a') g'( a') b'( a') | c''4 a' a'4. g'8 | \break
    g'8 a' b' a' g' a' b' a' | g'4 e' c''4. e'8 | \break
    e'4 d'8 c' d'4 g'8( a') | b'4 g' g'2 \bar "||" \break
    d''4 d''8 c'' b'4 b'8 a' | g'4 e' c''4. e'8 | \break
    e'4 c' d' g'8( a') | b'4 g' g'2 \bar "|."
  }
  \layout { }
  \midi { }
}
