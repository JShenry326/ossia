\version "2.27.6"
% John Stark & Son, 1902. Public domain piano engraving by Chris Sawer,
% revised by Simon Albrecht. Mutopia-2016/11/25-263.
% https://www.mutopiaproject.org/cgibin/piece-info.cgi?id=263
% Added double bass part. Written pitch sounds one octave lower.
\header {
  title = "The Entertainer"
  subtitle = "A Ragtime Two Step · Piano & Double Bass"
  composer = "Scott Joplin"
  copyright = "Mutopia No. 263 · Engraved with Ossia · https://ossia.apporz.com"
  tagline = ##f
}
#(set-global-staff-size 16.5)
\paper {
  indent = 13\mm
  ragged-last-bottom = ##f
}
global = {
  \key c \major
  \time 2/4
}

top = \relative c' {
  \global
  \tempo "Not fast" 4 = 80
  \clef treble

  %% to print RehearsalMark above MetronomeMark,
  %% align them to the same ‘break-align-symbol’
  \once\override Score.RehearsalMark.break-align-symbols = #'(time-signature)
  \mark "INTRO:"
  \voiceOne
  d''16 e c a ~ a b g8 |
  \oneVoice
  d16 e c a ~ a b g8 |

  d16 e c \change Staff = "down" \voiceOne a ~ a b a as |
  g8 r \change Staff = "up" \oneVoice   <g'' d b g>^^ d,16( dis) |

  e16 c'8 e,16 c'8 e,16 c' ~ |
    c4 ~ c16 <c' e, c> <d f, d> <dis fis, dis> |
    <e g, e> <c e, c> <d f, d> <e g, e> ~ <e g, e> <b d, b> <d f, d>8 |
    <c e, c>4 ~ <c e, c>8 d,,16( dis) |
    e16 c'8 e,16 c'8 e,16 c' ~ |
    c4 ~ c8 <a' c, a>16 <g c, g> |
    <fis c fis,>16 <a a,> <c c,> <e e,> ~ <e e,> <d d,> <c c,> <a a,> |
    <d f,! d>4 ~ <d f, d>8 d,,16([ dis)] |
    e16 c'8 e,16 c'8 e,16 c' ~ |
    c4 ~ c16 <c' e, c> <d f, d> <dis fis, dis> |
    <e g, e> <c e, c> <d f, d> <e g, e> ~ <e g, e> <b d, b> <d f, d>8 |
    <c e, c>4 ~ <c e, c>8 <c c,>16 <d d,> |
    <e e,> <c c,> <d d,> <e e,> ~ <e e,> <c c,> <d d,> <c c,> |
    <e e,> <c c,> <d d,> <e e,> ~ <e e,> <c c,> <d d,> <c c,> |
    <e g, e> <c e, c> <d f, d> <e g, e> ~ <e g, e> <b d, b> <d f, d>8 |
    <c e, c>4 ~ <c e, c>8 d,,16( dis) |
  \relative e' {
    e16 c'8 e,16 c'8 e,16 c' ~ |
    c4 ~ c16 <c' e, c> <d f, d> <dis fis, dis> |
    <e g, e> <c e, c> <d f, d> <e g, e> ~ <e g, e> <b d, b> <d f, d>8 |
    <c e, c>4 ~ <c e, c>8 d,,16( dis) |
    e16 c'8 e,16 c'8 e,16 c' ~ |
    c4 ~ c8 <a' c, a>16 <g c, g> |
    <fis c fis,>16 <a a,> <c c,> <e e,> ~ <e e,> <d d,> <c c,> <a a,> |
    <d f,! d>4 ~ <d f, d>8 d,,16([ dis)] |
    e16 c'8 e,16 c'8 e,16 c' ~ |
    c4 ~ c16 <c' e, c> <d f, d> <dis fis, dis> |
    <e g, e> <c e, c> <d f, d> <e g, e> ~ <e g, e> <b d, b> <d f, d>8 |
    <c e, c>4 ~ <c e, c>8 <c c,>16 <d d,> |
    <e e,> <c c,> <d d,> <e e,> ~ <e e,> <c c,> <d d,> <c c,> |
    <e e,> <c c,> <d d,> <e e,> ~ <e e,> <c c,> <d d,> <c c,> |
    <e g, e> <c e, c> <d f, d> <e g, e> ~ <e g, e> <b d, b> <d f, d>8 |
  }
    <c'' e, c>4 ~ <c e, c>16 <e, c e,> <f d f,> <fis dis fis,> |

  \break

  <g e g,>8  <a e a,>16 <g e g,> ~ <g e g,> <e c e,> <f d f,> <fis dis fis,> |
    <g e g,>8 <a e a,>16 <g e g,> ~ <g e g,> e c g |
    a b c d e d c d |
    g, e' f g a g e f |
    <g e g,>8 <a e a,>16 <g e g,> ~ <g e g,> <e c e,> <f d f,> <fis dis fis,> |
    <g e g,>8 <a e a,>16 <g e g,> ~ <g e g,> g a ais |
    <b g d> <b g d>8 <b fis c>16 ~ <b fis c> a <fis c> d |
    <g b,>4 ~ <g b,>16 <e c e,> <f d f,> <fis dis fis,> |
    <g e g,>8 <a e a,>16 <g e g,> ~ <g e g,> <e c e,> <f d f,> <fis dis fis,> |
    <g e g,>8 <a e a,>16 <g e g,> ~ <g e g,> e c g |
    a b c d e d c d |
    c4 ~ c16 g fis g |
    c8 a16 c ~ c a c a |
    g c e g ~ g e c g |
    <a fis>8 <c fis,> <e f,>16 <d f,>8 <c e,>16 ~ |
    <c e,>4 ~ <c e,>16 \ottava #1 <e' c e,> <f d f,> <fis dis fis,> \ottava #0 |
  \relative g'' {
    <g e g,>8  <a e a,>16 <g e g,> ~ <g e g,> <e c e,> <f d f,> <fis dis fis,> |
    <g e g,>8 <a e a,>16 <g e g,> ~ <g e g,> e c g |
    a b c d e d c d |
    g, e' f g a g e f |
    <g e g,>8 <a e a,>16 <g e g,> ~ <g e g,> <e c e,> <f d f,> <fis dis fis,> |
    <g e g,>8 <a e a,>16 <g e g,> ~ <g e g,> g a ais |
    <b g d> <b g d>8 <b fis c>16 ~ <b fis c> a <fis c> d |
    <g b,>4 ~ <g b,>16 <e c e,> <f d f,> <fis dis fis,> |
    <g e g,>8 <a e a,>16 <g e g,> ~ <g e g,> <e c e,> <f d f,> <fis dis fis,> |
    <g e g,>8 <a e a,>16 <g e g,> ~ <g e g,> e c g |
    a b c d e d c d |
    c4 ~ c16 g fis g |
    c8 a16 c ~ c a c a |
    g c e g ~ g e c g |
    <a fis>8 <c fis,> <e f,>16 <d f,>8 <c e,>16 ~ |
  }
    <c, e,>4 ~ <c e,>8 d,16 dis |

  \bar "||"

  e16 c'8 e,16 c'8 e,16 c' ~ |
  c4 ~ c16 <c' e, c> <d f, d> <dis fis, dis> |
  <e g, e> <c e, c> <d f, d> <e g, e> ~ <e g, e> <b d, b> <d f, d>8 |
  <c e, c>4 ~ <c e, c>8 d,,16( dis) |
  e16 c'8 e,16 c'8 e,16 c' ~ |
  c4 ~ c8 <a' c, a>16 <g c, g> |
  <fis c fis,>16 <a a,> <c c,> <e e,> ~ <e e,> <d d,> <c c,> <a a,> |
  <d f,! d>4 ~ <d f, d>8 d,,16([ dis)] |
  e16 c'8 e,16 c'8 e,16 c' ~ |
  c4 ~ c16 <c' e, c> <d f, d> <dis fis, dis> |
  <e g, e> <c e, c> <d f, d> <e g, e> ~ <e g, e> <b d, b> <d f, d>8 |
  <c e, c>4 ~ <c e, c>8 <c c,>16 <d d,> |
  <e e,> <c c,> <d d,> <e e,> ~ <e e,> <c c,> <d d,> <c c,> |
  <e e,> <c c,> <d d,> <e e,> ~ <e e,> <c c,> <d d,> <c c,> |
  <e g, e> <c e, c> <d f, d> <e g, e> ~ <e g, e> <b d, b> <d f, d>8 |
  <c e, c>4 <c e, c>8 r |

  \key f \major

  <a f>16 gis <a f>8 ~ <a f> <c a f> |
    << { <d bes f>2 } \\ { r8 bes,16 a bes c d8 } >> |
    <f d>16 e <f d>8 ~ <f d> <a f d> |
    << { <bes g d>4 ~ <bes g d>8. g16 } \\ { r8 g,16 fis g a bes8 } >> |
    d8 g16 d ~ d g d8 |
    c4 f |
    e16 gis b e ~ e d b! c |
    a4 bes! |
    <a f>16 gis <a f>8 ~ <a f> <c a f> |
    << { <d bes f>2 } \\ { r8 bes,16 a bes c d8 } >> |
    <f d>16 e <f d>8 ~ <f d> <a f d> |
    << { <bes g d>4 ~ <bes g d>8. g16 } \\ { r8 g,16 fis g a bes8 } >> |
    d8 g16 d ~ d g d8 |
    c4 <f b, gis>8. f16 |
    <<
      { \stemDown <a c, a>16 <c c,>8 <g bes,>16 ~ \stemUp g c, d e }
      \\ { s8. \hideNotes bes4*1/4 ~ \unHideNotes bes8 bes }
    >> |
    <f' a,>8 b,16( c d e f g) |
  \relative a'' {
    <a f>16 gis <a f>8 ~ <a f> <c a f> |
    << { <d bes f>2 } \\ { r8 bes,16 a bes c d8 } >> |
    <f d>16 e <f d>8 ~ <f d> <a f d> |
    << { <bes g d>4 ~ <bes g d>8. g16 } \\ { r8 g,16 fis g a bes8 } >> |
    d8 g16 d ~ d g d8 |
    c4 f |
    e16 gis b e ~ e d b! c |
    a4 bes! |
    <a f>16 gis <a f>8 ~ <a f> <c a f> |
    << { <d bes f>2 } \\ { r8 bes,16 a bes c d8 } >> |
    <f d>16 e <f d>8 ~ <f d> <a f d> |
    << { <bes g d>4 ~ <bes g d>8. g16 } \\ { r8 g,16 fis g a bes8 } >> |
    d8 g16 d ~ d g d8 |
    c4 <f b, gis>8. f16 |
    <<
      { \stemDown <a c, a>16 <c c,>8 <g bes,>16 ~ \stemUp g c, d e }
      \\ { s8. \hideNotes bes4*1/4 ~ \unHideNotes bes8 bes }
    >> |
  }
    <f a,>8 r <f' c a f> r |

  \key c \major
  \bar "||"

  \break

  c,8 a16 c ~ c a c a |
  g c e g ~ g e c g |
  <a fis>8 <c fis,> <e f,>16 <d f,>8 <c e,>16 ~ |
  <c e,>4 <c' g e c>8 r |

  <f,, d>8 <e cis>16 <f d> ~ <f d> <e cis> <f d>8 |
    r16 a <d f,> a c d c a |
    <g e>8 <fis dis>16 <g e> ~ <g e> <fis dis> <g e>8 |
    r16 c <e g,> c d e d c |
    <d b>8 <cis ais>16 <d b> ~ <d b> <cis ais> <d b>8 |
    r16 f <a b,> f g a g f |
    <c' c,> <c c,> <c c,>4 <a c,>8 |
    <g c,> <g, e>16 <g e> <g e>8 <g e> |
    <f d> <e cis>16 <f d> ~ <f d> <e cis> <f d>8 |
    r16 a <d f,> a c d c a |
    <g e>8 <fis dis>16 <g e> ~ <g e> <fis dis> <g e>8 |
    r16 c <e g,> c d e d c |
    a gis a <g' a,> ~ <g a,> <f a,>8 <c a>16 |
    <e g,> dis e a ~ a c g e |
    <c fis,>8 <c fis,> <e b f>16 <d b f>8 <c g e>16 ~ |
    <c g e>8 <g e>16 <g e> <g e>8 <g e> |
  \relative f''' {
    <f,, d>8 <e cis>16 <f d> ~ <f d> <e cis> <f d>8 |
    r16 a <d f,> a c d c a |
    <g e>8 <fis dis>16 <g e> ~ <g e> <fis dis> <g e>8 |
    r16 c <e g,> c d e d c |
    <d b>8 <cis ais>16 <d b> ~ <d b> <cis ais> <d b>8 |
    r16 f <a b,> f g a g f |
    <c' c,> <c c,> <c c,>4 <a c,>8 |
    <g c,> <g, e>16 <g e> <g e>8 <g e> |
    <f d> <e cis>16 <f d> ~ <f d> <e cis> <f d>8 |
    r16 a <d f,> a c d c a |
    <g e>8 <fis dis>16 <g e> ~ <g e> <fis dis> <g e>8 |
    r16 c <e g,> c d e d c |
    a gis a <g' a,> ~ <g a,> <f a,>8 <c a>16 |
    <e g,> dis e a ~ a c g e |
    <c fis,>8 <c fis,> <e b f>16 <d b f>8 <c g e>16 ~ |
  }
    <c g e>4 <c' g e c>8 r |
  \bar "|."
}

bottom = \relative c {
  \global
  \clef bass
  \change Staff = "up" \voiceTwo
  d''16 e c a ~ a b g8 |
  \change Staff = "down" \oneVoice
  d16 e c a ~ a b g8 |
  \voiceTwo
  d16 e c a ~ a b a as |
  g8 r \oneVoice <g g,>^^ <b' g> |

  \stemNeutral
  c,8 <c' g e> <g g,> <c bes g> |
    <f, f,> <c' a> <e, e,> <c' g> |
    g, <c' g e> g, <b' g f> |
    c, <c' g e> <c g e> <b g> |
    c, <c' g e> <g g,> <c bes g> |
    <f, f,> <c' a> <e, e,> <es es,> |
    <d d,> <c' a fis d> d, <c' a fis> |
    <b g> <g g,> <a a,> <b b,> |
    c, <c' g e> <g g,> <c bes g> |
    <f, f,> <c' a> <e, e,> <c' g> |
    g, <c' g e> g, <b' g f> |
    c, <c' g e> <e c g> r |
    <c c,> <e c g> <bes bes,> <e c g> |
    <a, a,> <f' c a> <as, as,> <f' c as> |
    <g, g,> <e' c g> g,, <b' g> |
    <c g c,> <g g,> <a a,> <b b,> |
  \relative c' {
    c,8 <c' g e> <g g,> <c bes g> |
    <f, f,> <c' a> <e, e,> <c' g> |
    g, <c' g e> g, <b' g f> |
    c, <c' g e> <c g e> <b g> |
    c, <c' g e> <g g,> <c bes g> |
    <f, f,> <c' a> <e, e,> <es es,> |
    <d d,> <c' a fis d> d, <c' a fis> |
    <b g> <g g,> <a a,> <b b,> |
    c, <c' g e> <g g,> <c bes g> |
    <f, f,> <c' a> <e, e,> <c' g> |
    g, <c' g e> g, <b' g f> |
    c, <c' g e> <e c g> r |
    <c c,> <e c g> <bes bes,> <e c g> |
    <a, a,> <f' c a> <as, as,> <f' c as> |
    <g, g,> <e' c g> g,, <b' g> |
  }
    <c g c,> <g g,> <c, c,> r |

  <c c,>8 <e' c g> g,, <e'' c g> |
    c, <e' c g> g,, <e'' c g> |
    f,, <f'' c a> f, <f' c as> |
    e, <e' c g> g,, <e'' c g> |
    c, <e' c g> g,, <e'' c g> |
    c, <e' c g> e, es |
    d <d' b g> d, <d' c a> |
    <d b g> <f,! f,!>^^ <e e,>^^ <d d,>^^ |
    <c c,>^^ <e' c g> g,, <e'' c g> |
    c, <e' c g> g,, <e'' c g> |
    f,, <f'' c a> f, <f' c as> |
    e, <e' c g> c, <e' c bes> |
    <f c a f> <f c a f> <dis c a fis> <dis c a fis> |
    <e c g> <e c g> <e c g> <e c g> |
    <c d,> <a d,> <b g> <b g> |
    <c c,> <g g,>-^ <e e,>-^ <d d,>-^ |
  \relative c {
    <c c,>8 <e' c g> g,, <e'' c g> |
    c, <e' c g> g,, <e'' c g> |
    f,, <f'' c a> f, <f' c as> |
    e, <e' c g> g,, <e'' c g> |
    c, <e' c g> g,, <e'' c g> |
    c, <e' c g> e, es |
    d <d' b g> d, <d' c a> |
    <d b g> <f,! f,!>^^ <e e,>^^ <d d,>^^ |
    <c c,>^^ <e' c g> g,, <e'' c g> |
    c, <e' c g> g,, <e'' c g> |
    f,, <f'' c a> f, <f' c as> |
    e, <e' c g> c, <e' c bes> |
    <f c a f> <f c a f> <dis c a fis> <dis c a fis> |
    <e c g> <e c g> <e c g> <e c g> |
    <c d,> <a d,> <b g> <b g> |
  }
    <c' c,> <g g,> <c, c,> r |

  \bar "||"

  c <c' g e> <g g,> <c bes g> |
  <f, f,> <c' a> <e, e,> <c' g> |
  g, <c' g e> g, <b' g f> |
  c, <c' g e> <c g e> <b g> |
  c, <c' g e> <g g,> <c bes g> |
  <f, f,> <c' a> <e, e,> <es es,> |
  <d d,> <c' a fis d> d, <c' a fis> |
  <b g> <g g,> <a a,> <b b,> |
  c, <c' g e> <g g,> <c bes g> |
  <f, f,> <c' a> <e, e,> <c' g> |
  g, <c' g e> g, <b' g f> |
  c, <c' g e> <e c g> r |
  <c c,> <e c g> <bes bes,> <e c g> |
  <a, a,> <f' c a> <as, as,> <f' c as> |
  <g, g,> <e' c g> g,, <b' g> |
  <c g c,> <g g,> <c, c,> r |

  \key f \major

  f,8 <f'' c a> c, <f' c a> |
    bes,, <f'' d bes> f, <f' d bes> |
    d,, <f'' d a> a,, <f'' d a> |
    g,, <d'' bes> d, <d' bes> |
    <bes bes,> <d bes> <g, g,> <gis gis,> |
    <a a,> <f' c a> d, <f' d a> |
    e, <e' d b> gis, <e' d b> |
    <e c a>4 << { <e c g!> } \\ { g,8 c, } >> |
    f,8 <f'' c a> c, <f' c a> |
    bes,, <f'' d bes> f, <f' d bes> |
    d,, <f'' d a> a,, <f'' d a> |
    g,, <d'' bes> d, <d' bes> |
    <bes bes,> <d bes> <g, g,> <gis gis,> |
    <a a,>16 <f f,> <e e,> <d d,> <des des,>4 |
    <c c,>8 <f' c a> <c c,> <c, c,> |
    <f f,> r r4 |
  \relative f {
    f,8 <f'' c a> c, <f' c a> |
    bes,, <f'' d bes> f, <f' d bes> |
    d,, <f'' d a> a,, <f'' d a> |
    g,, <d'' bes> d, <d' bes> |
    <bes bes,> <d bes> <g, g,> <gis gis,> |
    <a a,> <f' c a> d, <f' d a> |
    e, <e' d b> gis, <e' d b> |
    <e c a>4 << { <e c g!> } \\ { g,8 c, } >> |
    f,8 <f'' c a> c, <f' c a> |
    bes,, <f'' d bes> f, <f' d bes> |
    d,, <f'' d a> a,, <f'' d a> |
    g,, <d'' bes> d, <d' bes> |
    <bes bes,> <d bes> <g, g,> <gis gis,> |
    <a a,>16 <f f,> <e e,> <d d,> <des des,>4 |
    <c c,>8 <f' c a> <c c,> <c, c,> |
  }
    <f f,>8 r <f, f,> r |

  \key c \major
  \bar "||"

  <f'' c a f> <f c a f> <dis c a fis> <dis c a fis> |
  <e c g> <e c g> <e c g> <e c g> |
  <c d,> <a d,> <b g> <b g> |
  <c c,>4 <c, c,>8 r |

  f,8 <a' f> a, <a' f> |
    f, <a' f> a, <a' f> |
    c, <c' g e> g, <c' g e> |
    c, <c' g e> g, <c' g e> |
    g, <b' g f> b, <b' g f> |
    g, <b' g f> d, <b' g f> |
    <c fis, dis> <c fis, dis>4 <c fis, dis>8 |
    <c g e> r r4 |
    f,,8 <a' f> a, <a' f> |
    f, <a' f> a, <a' f> |
    c, <c' g e> g, <c' g e> |
    c, <c' g e> g, <c' g e> |
    <f, f,> <d d,> <e e,> <f f,> |
    <g g,> <e' c g> <dis c fis,> <e c g> |
    <a, a,> <d, d,> <g g,> <b b,> |
    <c c,> r r4 |
  \relative f {
    f,8 <a' f> a, <a' f> |
    f, <a' f> a, <a' f> |
    c, <c' g e> g, <c' g e> |
    c, <c' g e> g, <c' g e> |
    g, <b' g f> b, <b' g f> |
    g, <b' g f> d, <b' g f> |
    <c fis, dis> <c fis, dis>4 <c fis, dis>8 |
    <c g e> r r4 |
    f,,8 <a' f> a, <a' f> |
    f, <a' f> a, <a' f> |
    c, <c' g e> g, <c' g e> |
    c, <c' g e> g, <c' g e> |
    <f, f,> <d d,> <e e,> <f f,> |
    <g g,> <e' c g> <dis c fis,> <e c g> |
    <a, a,> <d, d,> <g g,> <b b,> |
  }
    <c c,>8 <g g,> <c, c,> r |
  \bar "|."
}

dyn = {
  s2\f
  s
  s
  s4. s8\>

  s2\p
    s4 s\<
    s2\f
    s4 s\>

    s2\p
    s4 s\<
    s2\f
    s4 s\>

    s2\p
    s4 s\<
    s2\f
    s

    s2*3
    s4 s\>
  s2\p
    s4 s\<
    s2\f
    s4 s\>

    s2\p
    s4 s\<
    s2\f
    s4 s\>

    s2\p
    s4 s\<
    s2\f
    s

    s2*3
    s2

  s2*8\f

    s2*3\p
    s4 s\>

    s2\p
    s\<
    s\!
    s2
  s2*8\f

    s2*3\p
    s4 s\>

    s2\p
    s\<
    s\!
    s4 s\>

  s2\p
  s4 s\<
  s2\f
  s4 s\>

  s2\p
  s4 s\<
  s2\f
  s4 s\>

  s2\p
  s4 s\<
  s2*2\f

  s2*4

  s2*12\f

    s2
    s4\< s\fz\>
    s2\f
    s2
  s2*12\f

    s2
    s4\< s\fz\>
    s2\f
    s2

  s2*4

  s2*15
    s2
  s2*15
    s2
}

bassLine = {
  \global \clef bass \transposition c
  R2*3 | g,8\mf^\markup \italic "pizz." r g, b, |
  c4-. g,-. | f,-. e,-. | g,8 r g, b, | c4-. r8 b, |
  c4-. g,-. | f8 r e ees | d4-. d8 fis, | g, g, a, b, |
  c4-. g,-. | f,-. e,-. | g,8 r g, b, | c4-. r |
  c4-. bes,-. | a,-. aes,-. | g,8 r g, b, |
    c8 g, a, b, |
  c4-. g,-. | f,-. e,-. | g,8 r g, b, | c4-. r8 b, |
  c4-. g,-. | f8 r e ees | d4-. d8 fis, | g, g, a, b, |
  c4-. g,-. | f,-. e,-. | g,8 r g, b, | c4-. r |
  c4-. bes,-. | a,-. aes,-. | g,8 r g, b, |
    c8 g, c r |
  c4-. g,-. | c-. g,-. | f,-. f,-. | e,-. g,-. |
    c4-. g,-. | c e8 ees | d4-. d-. | g,8 f e d |
    c4-. g,-. | c-. g,-. | f,-. f,-. | e,-. c-. |
    f,4-. fis,-. | g,8 r c4-. | d-. g,-. |
    c8 g, e, g, |
  c4-. g,-. | c-. g,-. | f,-. f,-. | e,-. g,-. |
    c4-. g,-. | c e8 ees | d4-. d-. | g,8 f e d |
    c4-. g,-. | c-. g,-. | f,-. f,-. | e,-. c-. |
    f,4-. fis,-. | g,8 r c4-. | d-. g,-. |
    c8 g, c r |
  c4-. g,-. | f,-. e,-. | g,8 r g, b, | c4-. r8 b, |
  c4-. g,-. | f8 r e ees | d4-. d8 fis, | g, g, a, b, |
  c4-. g,-. | f,-. e,-. | g,8 r g, b, | c4-. r |
  c4-. bes,-. | a,-. aes,-. | g,8 r g, b, | c8 g, c r |
  \key f \major
  f,4-. c-. | bes,-. f-. | d-. a,-. | g,8 r d4-. |
  bes,4 g,8 gis, | a,4-. d-. | e8 r gis, b, | a,4 g,8 c |
    f,4-. c-. | bes,-. f-. | d-. a,-. | g,8 r d4-. |
    bes,4 g,8 gis, | a,16 f e d des4 | c8 r c c |
    f,8 r r4 |
  f,4-. c-. | bes,-. f-. | d-. a,-. | g,8 r d4-. |
  bes,4 g,8 gis, | a,4-. d-. | e8 r gis, b, | a,4 g,8 c |
    f,4-. c-. | bes,-. f-. | d-. a,-. | g,8 r d4-. |
    bes,4 g,8 gis, | a,16 f e d des4 | c8 r c c |
    f,8 r f r |
  \key c \major
  f,4-. fis,-. | g,8 r c4-. | d-. g,-. | c4 c8 r |
  f,4-. a,-. | f,-. a,-. | c-. g,-. | c-. g,-. |
    g,-. b,-. | g,-. d-. | dis8 r dis fis | e r r4 |
    f,4-. a,-. | f,-. a,-. | c-. g,-. | c-. g,-. |
    f8 d e f | g4 fis8 g | a, d g, b, |
    c8 r r4 |
  f,4-. a,-. | f,-. a,-. | c-. g,-. | c-. g,-. |
    g,-. b,-. | g,-. d-. | dis8 r dis fis | e r r4 |
    f,4-. a,-. | f,-. a,-. | c-. g,-. | c-. g,-. |
    f8 d e f | g4 fis8 g | a, d g, b, |
    c8 g, c r |
  \bar "|."
}
duo = <<
  \new PianoStaff \with { instrumentName = "Piano" midiInstrument = "acoustic grand" } <<
    \new Staff = "up" \top
    \new Dynamics \dyn
    \new Staff = "down" \bottom
  >>
  \new Staff \with { instrumentName = "Bass" midiInstrument = "contrabass" } \bassLine
>>
\score {
  \duo
  \layout { \context { \Voice \override Tie.minimum-length = 3 } }
}
\score { \duo \midi { } }
