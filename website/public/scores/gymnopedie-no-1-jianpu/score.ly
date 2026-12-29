% ossia:notation=jianpu
\version "2.27.6"
% Erik Satie, 1ère Gymnopédie. Paris, second edition deposited in 1895.
% Mme Prévost, engraver. BnF btv1b520000770, pp. 1–4.
% https://imslp.org/wiki/Special:ReverseLookup/965445
% Piano Jianpu. Inner chords grouped on the lower staff.
\header {
  title = "Gymnopédie No. 1"
  subtitle = "第一号吉姆诺佩迪 · 双行钢琴简谱"
  composer = "Erik Satie"
  dedication = "À Mademoiselle Jeanne de Bret"
  tagline = ##f
  copyright = "Engraved with Ossia · https://ossia.apporz.com"
}
#(set-global-staff-size 19)
\paper {
  indent = 0
  ragged-last-bottom = ##f
  ragged-bottom = ##f
}
meter = {
  \key d \major
  \override Staff.TimeSignature.extra-offset = #'(0.8 . 0)
  \time 3/4
}
right = {
  \meter \tempo "Lent et douloureux" 4 = 72
  r2. | r2. | r2. | r2. |
  r4 fis''4\pp\< a'' | g'' fis'' cis'' | \break
  b' cis'' d'' | a'2.\> | fis'2.\f ~ | fis'2. ~ | fis'2. ~ | fis'2. | \break
  r4 fis''\pp\< a'' | g'' fis'' cis'' | b' cis'' d'' | a'2. | cis''2. | fis''2.\> | \break
  e'2.\! ~ | e'2. ~ | e'2. | a'4\p\< b' c'' | e'' d'' b' | d'' c'' b' | \break
  d''2.\> ~ | d''2\! d''4 | e''\< f'' g'' | a'' c'' d'' | e''\> d'' b' | d''2. ~ | \break
  d''2\! d''4 | g''2.\< |
  fis''2. | b'4 a' b' | cis'' d'' e'' | cis''\> d'' e'' | \break
  fis'4 d' <d' g'> | <c' e' g' c''>2. | <d' fis' a' d''>2.\! \bar "||" \break
  r2. | r2. | r2. | r2. |
  r4 fis''4\pp\< a'' | g'' fis'' cis'' | \break
  b' cis'' d'' | a'2.\> | fis'2.\f ~ | fis'2. ~ | fis'2. ~ | fis'2. | \break
  r4 fis''\pp\< a'' | g'' fis'' cis'' | b' cis'' d'' | a'2. | cis''2. | fis''2.\> | \break
  e'2.\! ~ | e'2. ~ | e'2. | a'4\p\< b' c'' | e'' d'' b' | d'' c'' b' | \break
  d''2.\> ~ | d''2\! d''4 | e''\< f'' g'' | a'' c'' d'' | e''\> d'' b' | d''2. ~ | \break
  d''2\! d''4 | g''2.\< |
  f''2. | b'4 c'' f'' | e''\> d'' c'' | e'' d'' c'' | \break
  f'4 d' <d' g'> | <c' e' g' c''>2. | <d' f' a' d''>2.\! \bar "|."
}
left = {
  \meter \clef bass
  \set Staff.midiMaximumVolume = #0.62
  \omit Staff.SustainPedal
  g,4\sustainOn <b d' fis'>2 <>\sustainOff | d,4\sustainOn <a cis' fis'>2 <>\sustainOff |
  g,4\sustainOn <b d' fis'>2 <>\sustainOff | d,4\sustainOn <a cis' fis'>2 <>\sustainOff |
  g,4\sustainOn <b d' fis'>2 <>\sustainOff | d,4\sustainOn <a cis' fis'>2 <>\sustainOff |
  g,4\sustainOn <b d' fis'>2 <>\sustainOff | d,4\sustainOn <a cis' fis'>2 <>\sustainOff |
  g,4\sustainOn <b d' fis'>2 <>\sustainOff | d,4\sustainOn <a cis' fis'>2 <>\sustainOff |
  g,4\sustainOn <b d' fis'>2 <>\sustainOff | d,4\sustainOn <a cis' fis'>2 <>\sustainOff |
  g,4\sustainOn <b d' fis'>2 <>\sustainOff | d,4\sustainOn <a cis' fis'>2 <>\sustainOff |
  g,4\sustainOn <b d' fis'>2 <>\sustainOff | d,4\sustainOn <a cis' fis'>2 <>\sustainOff |
  g,4\sustainOn <a cis' fis'>2 <>\sustainOff | b,,4\sustainOn <b d' fis'>2 <>\sustainOff |
  e,4\sustainOn <g b>2 <>\sustainOff | e,4\sustainOn <b d' g'>2 <>\sustainOff | c,4\sustainOn <f a d'>2 <>\sustainOff |
  a,,4\sustainOn <a c' e'>2 <>\sustainOff | d,4\sustainOn <a cis' e'>2 <>\sustainOff | d,4\sustainOn <d a cis' e'>2 <>\sustainOff |
  d,4\sustainOn <c e a d'>2 <>\sustainOff | d,4\sustainOn <c e a d'>2 <>\sustainOff |
  d,4\sustainOn <a c' f'>2 <>\sustainOff | d,4\sustainOn <a c' e'>2 <>\sustainOff | d,4\sustainOn <d g b e'>2 <>\sustainOff |
  d,4\sustainOn <c e a d'>2 <>\sustainOff | d,4\sustainOn <c e a d'>2 <>\sustainOff | e,4\sustainOn <b e' g'>2 <>\sustainOff |
  g,4\sustainOn <a cis' fis'>2 <>\sustainOff | b,,4\sustainOn <b d' fis'>2 <>\sustainOff |
  e,4\sustainOn <cis' e' a'>2 <>\sustainOff | e,4\sustainOn <a cis' fis'>2 <>\sustainOff |
  e,4\sustainOn <b, a> <e b> <>\sustainOff | <g, fis>2. | <d, a, d>2. |
  g,4\sustainOn <b d' fis'>2 <>\sustainOff | d,4\sustainOn <a cis' fis'>2 <>\sustainOff |
  g,4\sustainOn <b d' fis'>2 <>\sustainOff | d,4\sustainOn <a cis' fis'>2 <>\sustainOff |
  g,4\sustainOn <b d' fis'>2 <>\sustainOff | d,4\sustainOn <a cis' fis'>2 <>\sustainOff |
  g,4\sustainOn <b d' fis'>2 <>\sustainOff | d,4\sustainOn <a cis' fis'>2 <>\sustainOff |
  g,4\sustainOn <b d' fis'>2 <>\sustainOff | d,4\sustainOn <a cis' fis'>2 <>\sustainOff |
  g,4\sustainOn <b d' fis'>2 <>\sustainOff | d,4\sustainOn <a cis' fis'>2 <>\sustainOff |
  g,4\sustainOn <b d' fis'>2 <>\sustainOff | d,4\sustainOn <a cis' fis'>2 <>\sustainOff |
  g,4\sustainOn <b d' fis'>2 <>\sustainOff | d,4\sustainOn <a cis' fis'>2 <>\sustainOff |
  g,4\sustainOn <a cis' fis'>2 <>\sustainOff | b,,4\sustainOn <b d' fis'>2 <>\sustainOff |
  e,4\sustainOn <g b>2 <>\sustainOff | e,4\sustainOn <b d' g'>2 <>\sustainOff | c,4\sustainOn <f a d'>2 <>\sustainOff |
  a,,4\sustainOn <a c' e'>2 <>\sustainOff | d,4\sustainOn <a cis' e'>2 <>\sustainOff | d,4\sustainOn <d a cis' e'>2 <>\sustainOff |
  d,4\sustainOn <c e a d'>2 <>\sustainOff | d,4\sustainOn <c e a d'>2 <>\sustainOff |
  d,4\sustainOn <a c' f'>2 <>\sustainOff | d,4\sustainOn <a c' e'>2 <>\sustainOff | d,4\sustainOn <d g b e'>2 <>\sustainOff |
  d,4\sustainOn <c e a d'>2 <>\sustainOff | d,4\sustainOn <c e a d'>2 <>\sustainOff | e,4\sustainOn <b e' g'>2 <>\sustainOff |
  e,4\sustainOn <a d' f' a'>2 <>\sustainOff | e,4\sustainOn <a c' f'>2 <>\sustainOff |
  e,4\sustainOn <c' e' a'>2 <>\sustainOff | e,4\sustainOn <a c' f' a'>2 <>\sustainOff |
  e,4\sustainOn <b, a> <e b> <>\sustainOff | <g, f>2. | <d, a, d>2. |
}
\score {
  \new PianoStaff <<
    \new Staff \with { midiInstrument = "acoustic grand" } \right
    \new Staff \with { midiInstrument = "acoustic grand" } \left
  >>
  \layout { }
  \midi { }
}
