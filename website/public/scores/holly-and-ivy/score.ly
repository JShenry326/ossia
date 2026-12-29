\version "2.27.6"
% Christmas Carols (1922) · The Holly and the Ivy
% https://www.gutenberg.org/files/72492/72492-h/images/hollyivy.jpg
% The violin carries the melody. Viola and cello recast the inner and bass lines of Lucy E. Broadwood’s harmonization.
\header {
  title = "冬青与常春藤"
  subtitle = "The Holly and the Ivy"
  composer = "Traditional"
  copyright = "Engraved with Ossia · https://ossia.apporz.com"
  tagline = ##f
}
#(set-global-staff-size 17)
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
      \clef treble \key f \major \time 6/8 \tempo 4. = 76
      \partial 8 d'8\mp | a'4 a'8 a'( g') a' | bes'4. a'4 d'8 |
      e'( f') g' f' e' f' | d'4.~ d'8 r d' | \break
      a'4 a'8 a'4 d''8 | c''4 bes'8 a'4 gis'8 |
      a'4 b'8 c''4 b'8 | a'4.~ a'8 r e' | \break
      e'4\mf f'8 g'4 a'8 | g'4( f'8) e'4 a'8 |
      a'( f') a' a'( g') f' | e'4.~ e'8 r a' | \break
      b'4 b'8 cis''4 cis''8 | d''4 a'8 a'4 d''8 |
      d''8( c'') bes' a'( g') fis' | \break
      g'4.~ g'8 r bes' |
      a'8( bes') g' f'4 e'8 | d'4.~ d'4\fermata \bar "|."
    }
    \new Staff \with { instrumentName = "Vla." midiInstrument = "viola" } {
      \clef alto \key f \major \time 6/8
      \partial 8 r8 | f4\p f8 f e f | g4 f8 f4 f8 |
      g8 a bes a g a | f4 g8 a4 bes8 |
      c'4.~ c'4 bes8 | a4 d'8 c'4 b8 |
      c'4 a8 a g gis | a4 e8 a4 r8 |
      cis4\mp d8 e4 f8 | e4 d8 cis4 cis8 |
      d4 f8 f e d | cis4. a4 r8 |
      r4 a8 g a e | f4. fis4 a8 |
      bes4. c'4. | d'8 a g g f e |
      f4 g8 a4 cis'8 | d'4. a4\fermata \bar "|."
    }
    \new Staff \with { instrumentName = "Vc." midiInstrument = "cello" } {
      \clef bass \key f \major \time 6/8
      \partial 8 r8 | d2.\p | d2. | d2. | d4. d |
      f2. | f2. | f4 e8 d4. | a,4. a,4 r8 |
      a,2.\mp | a,2. | a,2. | a,4. a,4 r8 |
      e4. e | a4. d | g4. d | bes,4. c |
      d4 e8 f4 a,8 | d4. d4\fermata \bar "|."
    }
  >>
  \layout { }
  \midi { }
}
