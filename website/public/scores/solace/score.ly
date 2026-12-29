\version "2.27.6"
\language "english"
% Scott Joplin, Solace (1909). Piano treble from Magnus Lewis-Smith's
% public domain engraving, Mutopia-2015/01/25-482.
% https://www.mutopiaproject.org/cgibin/piece-info.cgi?id=482
% New nylon-string guitar accompaniment in standard tuning.
\header {
  title = "Solace"
  subtitle = "A Mexican Serenade · Piano & Guitar"
  composer = "Scott Joplin"
  copyright = "Mutopia No. 482 · Engraved with Ossia · https://ossia.apporz.com"
  tagline = ##f
}
#(set-global-staff-size 18)
\paper {
  indent = 15\mm
  system-system-spacing.padding = #8
  ragged-last-bottom = ##f
}
ohs = { \once \override Stem.transparent = ##t }
introRHnotes =  \relative c'' {
    \clef treble
    \slurUp
    \once \override TextScript.extra-offset = #'(-3 . 1)
    c8.\mf^\markup{\larger \bold{"Very slow march time"}}( d16) e( ds) e8 |
    \stemUp
    g8.( a16) g8 a16( b) |
    c8.( ds,16) e( gs, a8) |
    \stemNeutral
    \slurNeutral
    a8( g4) c8 |
}

partOneRHnotes =  \relative b' {
    b16\mf( bf a g~g gs a as) |
        b( <d f> <cs g'> <d f>)~<d f>( <cs g'> <d f> b) |
        c( b a g)~g( gs a b) |
        c( <e g> <ds a'> <e g>)~<e g>( <ds a'> <e g> cs) |

        d( f a <d f,>)~<d f,> f,( e d)~ |
        d <af d, c>8 <g d b>16~<g d b>8^( d') |
        c16( e g <c e,>)~<c e,> e,( d c)~ |
        c <fs, c>8 <g e c>16~<g e c>8^( c) |

        b16( bf a g~g gs a as) |
        b( <d f> <cs g'> <d f>)~<d f>( <cs g'> <d f> b) |
        c( b a g~g gs a b) |
        c( <e g> <ds a'> <e g>)~<e g>( <ds a'> <e g> bf) |

        a <a' f>8 <c a f c>16~<c a f c>(\< <b b,> <c c,> <d d,>)\! |
        <ds c a ds,>4->~<d c a d,>8( <af f c af>) |
        <g e c g>4~<g e c g>16 <d f d'>8( <e g e'>16) |
    \relative c'' { <c e c'>4 e16( d c8) | }
  \relative b' {
    b16\mf( bf a g~g gs a as) |
        b( <d f> <cs g'> <d f>)~<d f>( <cs g'> <d f> b) |
        c( b a g)~g( gs a b) |
        c( <e g> <ds a'> <e g>)~<e g>( <ds a'> <e g> cs) |

        d( f a <d f,>)~<d f,> f,( e d)~ |
        d <af d, c>8 <g d b>16~<g d b>8^( d') |
        c16( e g <c e,>)~<c e,> e,( d c)~ |
        c <fs, c>8 <g e c>16~<g e c>8^( c) |

        b16( bf a g~g gs a as) |
        b( <d f> <cs g'> <d f>)~<d f>( <cs g'> <d f> b) |
        c( b a g~g gs a b) |
        c( <e g> <ds a'> <e g>)~<e g>( <ds a'> <e g> bf) |

        a <a' f>8 <c a f c>16~<c a f c>(\< <b b,> <c c,> <d d,>)\! |
        <ds c a ds,>4->~<d c a d,>8( <af f c af>) |
        <g e c g>4~<g e c g>16 <d f d'>8( <e g e'>16) |
  }
    \relative c'' { <c e c'>8 e16(\< f) <g e>8 <gs e>-^\! | }
}

partTwoRHnotes =  \relative f'' {
    << { \stemNeutral <f a>8 c32( d e f \stemUp g16)( f8) \tuplet 3/2 { f32 g f } } \\

           { s4\f a,8. af16 } >> |
        <af f'>16\> <g e'> <g e'> <fs c' ds>\!~<fs c' ds>8 <f b d> |
        <e as cs>4\mp( <f b d>8) <e b' e> |
        <e a c e>8 e'16(\< f) <e g>8 <e gs>-^\! |

        << { \stemNeutral <f a>8 c32( d e f \stemUp g16)( f8) \tuplet 3/2 { f32 g f } } \\
           { s4\f a,8. af16 } >> |
        <af f'>16 <g e'> <g e'> <g c e>~<g c e>8 <g bf e> |
        << { e'16( d e b)~b( d a8) } \\
           { <g b>8. g16~g8 <fs c> } >> |
        << { a8( g4) } \\
           { <f b,>4 } >>  <b d g>8 |

        << { g'16( f8) e16 } \\
           { <d a>4 } >> <f d f,>16( <g e g,> <a f a,> <as f as,>) |
        <b f d b>4. <g? d b>8 |
        << { g16( f8) e16 } \\
           { <d a>4 } >> <f d f,>16( <g e g,> <a f a,> <as f as,>) |
        <b f d b>4. <b f d b>8 |

        <c e, c>4~<c e, c>16 <c c,>( <d d,> <e e,>) |
        <e a, e>8( <d a d,>4) <f, d c f,>8\mp |
        \stemDown
        <f d b f>8 <g d b g>~<g d b g>16 g,( <f b e>8) |
        \stemNeutral
    \relative c'' { <c e,>8 e16(\< f) <g e>8 <gs e>\!-^ | }
  \relative f'' {
    << { \stemNeutral <f a>8 c32( d e f \stemUp g16)( f8) \tuplet 3/2 { f32 g f } } \\

           { s4\f a,8. af16 } >> |
        <af f'>16\> <g e'> <g e'> <fs c' ds>\!~<fs c' ds>8 <f b d> |
        <e as cs>4\mp( <f b d>8) <e b' e> |
        <e a c e>8 e'16(\< f) <e g>8 <e gs>-^\! |

        << { \stemNeutral <f a>8 c32( d e f \stemUp g16)( f8) \tuplet 3/2 { f32 g f } } \\
           { s4\f a,8. af16 } >> |
        <af f'>16 <g e'> <g e'> <g c e>~<g c e>8 <g bf e> |
        << { e'16( d e b)~b( d a8) } \\
           { <g b>8. g16~g8 <fs c> } >> |
        << { a8( g4) } \\
           { <f b,>4 } >>  <b d g>8 |

        << { g'16( f8) e16 } \\
           { <d a>4 } >> <f d f,>16( <g e g,> <a f a,> <as f as,>) |
        <b f d b>4. <g? d b>8 |
        << { g16( f8) e16 } \\
           { <d a>4 } >> <f d f,>16( <g e g,> <a f a,> <as f as,>) |
        <b f d b>4. <b f d b>8 |

        <c e, c>4~<c e, c>16 <c c,>( <d d,> <e e,>) |
        <e a, e>8( <d a d,>4) <f, d c f,>8\mp |
        \stemDown
        <f d b f>8 <g d b g>~<g d b g>16 g,( <f b e>8) |
        \stemNeutral
  }
    \relative c'' { <c e,>4 e16(d c8) | }
}

partThreeRHnotes =  \relative b' {

    b16\mf( bf a g~g gs a as) |
    b( <d f> <cs g'> <d f>)~<d f>( <cs g'> <d f> b) |
    c( b a g)~g( gs a b) |
    c( <e g> <ds a'> <e g>)~<e g>( <ds a'> <e g> cs) |

    d( f a <d f,>)~<d f,> f,( e d)~ |
    d <af d, c>8 <g d b>16~<g d b>8 d' |
    c16( e g <c e,>)~<c e,> e, d c~ |
    c <fs, c>8 <g e c>16~<g e c>8 c |

    b16( bf a g~g gs a as) |
    b( <d f> <cs g'> <d f>~<d f> <cs g'> <d f> b) |
    c( b a g~g gs a b) |
    c( <e g> <ds a'> <e g>)~<e g>( <ds a'> <e g> bf) |

    a <a' f>8 <c a f c>16~<c a f c>(\< <b b,> <c c,> <d d,>)\! |
    <ds c a ds,>4->~<d c a d,>8( <af f c af>) |
    <g e c g>4~<g e c g>16 <d f d'>8( <e g e'>16) |
    <c e c'>4~<c e c'>8\> <e, bf>\! |
}

partFourRHnotes =  \relative f' {
    \key f \major
    << { f4~ <f c>16( a <a d f>8) } \\
           { \once\override DynamicText.extra-offset = #'(0 . -1)
             a,16(\mp bf b c)~ \ohs c8 s8  } >>  |
        << { s8. \ohs bf'16~ bf bf <d f>8 } \\
           { <g, d' f>8. <g bf>16~ g8 g} >> |
        << { s8. \ohs e'16~ e ds e8 } \\
           { <f d g,>8. <e c g>16~ <c g>8 <bf g> } >> |
        <f a e'>8. <f a>16~ <f a>8 <e bf>\fermata |

        << { f4^\markup{\bold "a tempo"}~ f16( a c d) } \\
           { a,16( bf b c\<)~ c8( a'8\!)  } >>  |
        << { e'4~ e16( ds) e8 } \\
           { r16\mf c( b a)~ a8 <e a c> } >> |
        << { e'4~ e16 ds e8 } \\

           { b16\rest b( a gs)~ gs8 <gs e> } \\
           { \stemDown e4. s8 } >> |
        <e a e'>4~ <e a e'>8 <e bf>\mp\fermata |

        << { f4^\markup{\bold "a tempo"}~ <f c>16( a <a d f>8) } \\
           { a,16( bf b c)~ \ohs c8 s8  } >>  |
        << { s8. \ohs bf'16~ bf bf <d f>8 } \\
           { <g, d' f>8. <g bf>16~ g8 g} >> |
        << { s8. \ohs e'16~ e ds e8 } \\
           { <f d g,>8. <e c g>16~ <c g>8 <bf g> } >> |
        <f a e'>8. <f a>16~ <f a>8 <f a> |

        << { <f bf>8. <f bf>16~ bf( c bf8) } \\
           { s8. \ohs f16~ f8 f } >> |
        <f a>16 <f a>8 <f gs>16~ <f gs>8 <f gs d'> |
        << { d'16 c8 bf16~ <bf e, d>8 <a e c> } \\
           { <a f>8. <e d>16~
             \once\override NoteColumn.force-hshift = #1
             \ohs \tieNeutral<e d>8 s8 } >> |
    <f a,>4. <e bf>8\fermata |
  \relative f' {
    << { f4~ <f c>16( a <a d f>8) } \\
           { \once\override DynamicText.extra-offset = #'(0 . -1)
             a,16(\mp bf b c)~ \ohs c8 s8  } >>  |
        << { s8. \ohs bf'16~ bf bf <d f>8 } \\
           { <g, d' f>8. <g bf>16~ g8 g} >> |
        << { s8. \ohs e'16~ e ds e8 } \\
           { <f d g,>8. <e c g>16~ <c g>8 <bf g> } >> |
        <f a e'>8. <f a>16~ <f a>8 <e bf>\fermata |

        << { f4^\markup{\bold "a tempo"}~ f16( a c d) } \\
           { a,16( bf b c\<)~ c8( a'8\!)  } >>  |
        << { e'4~ e16( ds) e8 } \\
           { r16\mf c( b a)~ a8 <e a c> } >> |
        << { e'4~ e16 ds e8 } \\

           { b16\rest b( a gs)~ gs8 <gs e> } \\
           { \stemDown e4. s8 } >> |
        <e a e'>4~ <e a e'>8 <e bf>\mp\fermata |

        << { f4^\markup{\bold "a tempo"}~ <f c>16( a <a d f>8) } \\
           { a,16( bf b c)~ \ohs c8 s8  } >>  |
        << { s8. \ohs bf'16~ bf bf <d f>8 } \\
           { <g, d' f>8. <g bf>16~ g8 g} >> |
        << { s8. \ohs e'16~ e ds e8 } \\
           { <f d g,>8. <e c g>16~ <c g>8 <bf g> } >> |
        <f a e'>8. <f a>16~ <f a>8 <f a> |

        << { <f bf>8. <f bf>16~ bf( c bf8) } \\
           { s8. \ohs f16~ f8 f } >> |
        <f a>16 <f a>8 <f gs>16~ <f gs>8 <f gs d'> |
        << { d'16 c8 bf16~ <bf e, d>8 <a e c> } \\
           { <a f>8. <e d>16~
             \once\override NoteColumn.force-hshift = #1
             \ohs \tieNeutral<e d>8 s8 } >> |
  }
    \stemUp <f a,>4~ <f a,>8\< d'16(\fermata f)\! \stemNeutral |
}

partFiveRHnotes =  \relative b'' {
    <bf f>16\f <bf e,> <bf ds,> <bf e,>~ <bf e,> <bf ds,>8 <bf e,>16 |
        <bf f>16 <bf e,> <bf ds,> <bf e,>~ <bf e,> <bf ds,>8 <bf e,>16 |
        <a e>16 <a d,> <a cs,> <a d,>~ <a d,>4~ |
        <a d,>4~ <a d,>16 <d, a>8 <c a>16 |

        <c a>16( <bf g> <a fs> <bf g>)~ <bf g> <a fs>8 <bf g>16 |
        <c a>16( <bf g> <a fs> <bf g>)~ <bf g> <a fs>8 <bf g>16 |
        <bf g>16 <a f?> <bf g> <c a>~ <c a>4~ |
        <c a>4 ~ <c a>8 d16(\fermata f) |

        <bf f>16 <bf e,> <bf ds,> <bf e,>~ <bf e,> <bf ds,>8 <bf e,>16 |
        <bf f>16 <bf e,> <bf ds,> <bf e,>~ <bf e,> <bf ds,>8 <bf e,>16 |
        \context Voice = "lower" { <a e>16 <a d,> <a cs,> <a d,>~ <a d,>4~} |
        << \context Voice = "upper" { \stemUp\tieUp\slurUp \ohs a4 ~ a16 a( f ef) } \\
           \context Voice = "lower" { \stemDown\tieNeutral <a d,>4~ \tieDown d,16 c8. } >> |

        << { d16( f d f)~ f f8( d16) }\\
           { bf 8. gs16~ gs gs8. } >> |
        << { d'16( f d c)~ c f8( g16) } \\
           { a,8. a16~ a bf8. } >> |
        << { s8. \ohs c16~ <c a>16 a8( g?16) } \\
           { <a' c,>16^( <gs b,> <a c,> <c, a>)~ a e8. } >> |
    f4. d'16\fermata f |
  \relative b'' {
    <bf f>16\f <bf e,> <bf ds,> <bf e,>~ <bf e,> <bf ds,>8 <bf e,>16 |
        <bf f>16 <bf e,> <bf ds,> <bf e,>~ <bf e,> <bf ds,>8 <bf e,>16 |
        <a e>16 <a d,> <a cs,> <a d,>~ <a d,>4~ |
        <a d,>4~ <a d,>16 <d, a>8 <c a>16 |

        <c a>16( <bf g> <a fs> <bf g>)~ <bf g> <a fs>8 <bf g>16 |
        <c a>16( <bf g> <a fs> <bf g>)~ <bf g> <a fs>8 <bf g>16 |
        <bf g>16 <a f?> <bf g> <c a>~ <c a>4~ |
        <c a>4 ~ <c a>8 d16(\fermata f) |

        <bf f>16 <bf e,> <bf ds,> <bf e,>~ <bf e,> <bf ds,>8 <bf e,>16 |
        <bf f>16 <bf e,> <bf ds,> <bf e,>~ <bf e,> <bf ds,>8 <bf e,>16 |
        \context Voice = "lower" { <a e>16 <a d,> <a cs,> <a d,>~ <a d,>4~} |
        << \context Voice = "upper" { \stemUp\tieUp\slurUp \ohs a4 ~ a16 a( f ef) } \\
           \context Voice = "lower" { \stemDown\tieNeutral <a d,>4~ \tieDown d,16 c8. } >> |

        << { d16( f d f)~ f f8( d16) }\\
           { bf 8. gs16~ gs gs8. } >> |
        << { d'16( f d c)~ c f8( g16) } \\
           { a,8. a16~ a bf8. } >> |
        << { s8. \ohs c16~ <c a>16 a8( g?16) } \\
           { <a' c,>16^( <gs b,> <a c,> <c, a>)~ a e8. } >> |
  }
    f,4 <f a c f>8-^ r^\markup{\bold\italic "Fine"}
}

guitar = {
  \time 2/4
  c8.\5 d16\4 e\4 ds\4 e8\4 |
  g8.\3 a16\3 g8\3 a16\3 b\2 |
  c'8.\2 ds16\4 e\4 gs\3 a8\3 | f8\4 e4\4 e16\4 ef\4 |
  d8.\4 g16\3 <b\2 f'\1>8 d\4 | g,8.\6 g16\3 <b\2 f'\1>8 ds\4 |
  e8.\4 g16\3 <c'\2 e'\1>8 g\3 | c8.\5 g16\3 <c'\2 e'\1>8 e\4 |
  d8.\4 a16\3 <d'\2 f'\1>8 a\3 | f8\4 f\4 d16\4 e\4 f8\4 |
  e8.\4 g16\3 <c'\2 e'\1>8 g\3 | ds8\4 e\4 c16\5 d\4 e\4 ef\4 |
  d8.\4 g16\3 <b\2 f'\1>8 d\4 | g,8.\6 g16\3 <b\2 f'\1>8 ds\4 |
  e8.\4 g16\3 <c'\2 e'\1>8 g\3 | c8.\5 g16\3 <c'\2 e'\1>8 c\5 |
  f8.\4 a16\3 <c'\2 f'\1>8 a\3 | fs4\4 f\4 |
  r16 e\4 f\4 fs\4 g8\3 <g,\6 b\2> |
    c16\5 e\4 f\4 fs\4 g\3 f\4 e\4 ef\4 |
  d8.\4 g16\3 <b\2 f'\1>8 d\4 | g,8.\6 g16\3 <b\2 f'\1>8 ds\4 |
  e8.\4 g16\3 <c'\2 e'\1>8 g\3 | c8.\5 g16\3 <c'\2 e'\1>8 e\4 |
  d8.\4 a16\3 <d'\2 f'\1>8 a\3 | f8\4 f\4 d16\4 e\4 f8\4 |
  e8.\4 g16\3 <c'\2 e'\1>8 g\3 | ds8\4 e\4 c16\5 d\4 e\4 ef\4 |
  d8.\4 g16\3 <b\2 f'\1>8 d\4 | g,8.\6 g16\3 <b\2 f'\1>8 ds\4 |
  e8.\4 g16\3 <c'\2 e'\1>8 g\3 | c8.\5 g16\3 <c'\2 e'\1>8 c\5 |
  f8.\4 a16\3 <c'\2 f'\1>8 a\3 | fs4\4 f\4 |
  r16 e\4 f\4 fs\4 g8\3 <g,\6 b\2> |
    <c\5 e\4 g\3>8 r r <c\5 bf\3> |
  f,8.\6 a16\3 <c'\2 f'\1>8 f,\6 | c8.\5 a16\3 <a\3 ds'\2>8 af\3 |
    g,8.\6 g16\3 <b\2 f'\1>8 gs,\6 | a,8.\5 a16\3 <c'\2 e'\1>8 c\5 |
    f,8.\6 a16\3 <c'\2 f'\1>8 f,\6 | c8.\5 g16\3 <c'\2 e'\1>8 cs\5 |
    d8.\4 g16\3 b8\2 d\4 | g,8.\6 g16\3 <b\2 f'\1>8 g,\6 |
    d8.\4 a16\3 <d'\2 f'\1>8 d\4 | gs,8.\6 d16\4 <b\2 f'\1>8 g,\6 |
    d8.\4 a16\3 <d'\2 f'\1>8 d\4 | gs,8.\6 d16\4 <b\2 f'\1>8 gs,\6 |
    a,8.\5 a16\3 <c'\2 e'\1>8 a,\5 | f,8.\6 a16\3 <d'\2 f'\1>8 af,\6 |
    g,8.\6 g16\3 <b\2 f'\1>8 g,\6 |
    <c\5 g\3>8 r r <c\5 bf\3> |
  f,8.\6 a16\3 <c'\2 f'\1>8 f,\6 | c8.\5 a16\3 <a\3 ds'\2>8 af\3 |
    g,8.\6 g16\3 <b\2 f'\1>8 gs,\6 | a,8.\5 a16\3 <c'\2 e'\1>8 c\5 |
    f,8.\6 a16\3 <c'\2 f'\1>8 f,\6 | c8.\5 g16\3 <c'\2 e'\1>8 cs\5 |
    d8.\4 g16\3 b8\2 d\4 | g,8.\6 g16\3 <b\2 f'\1>8 g,\6 |
    d8.\4 a16\3 <d'\2 f'\1>8 d\4 | gs,8.\6 d16\4 <b\2 f'\1>8 g,\6 |
    d8.\4 a16\3 <d'\2 f'\1>8 d\4 | gs,8.\6 d16\4 <b\2 f'\1>8 gs,\6 |
    a,8.\5 a16\3 <c'\2 e'\1>8 a,\5 | f,8.\6 a16\3 <d'\2 f'\1>8 af,\6 |
    g,8.\6 g16\3 <b\2 f'\1>8 g,\6 |
    c16\5 e\4 f\4 fs\4 g\3 f\4 e\4 ef\4 |
  d8.\4 g16\3 <b\2 f'\1>8 d\4 | g,8.\6 g16\3 <b\2 f'\1>8 ds\4 |
  e8.\4 g16\3 <c'\2 e'\1>8 g\3 | c8.\5 g16\3 <c'\2 e'\1>8 e\4 |
  d8.\4 a16\3 <d'\2 f'\1>8 a\3 | f8\4 f\4 d16\4 e\4 f8\4 |
  e8.\4 g16\3 <c'\2 e'\1>8 g\3 | ds8\4 e\4 c16\5 d\4 e\4 ef\4 |
  d8.\4 g16\3 <b\2 f'\1>8 d\4 | g,8.\6 g16\3 <b\2 f'\1>8 ds\4 |
  e8.\4 g16\3 <c'\2 e'\1>8 g\3 | c8.\5 g16\3 <c'\2 e'\1>8 c\5 |
  f8.\4 a16\3 <c'\2 f'\1>8 a\3 | fs4\4 f\4 |
  r16 e\4 f\4 fs\4 g8\3 <g,\6 b\2> | <c\5 e\4 g\3>4. <c\5 bf\3>8 |
  \key f \major
  f16\4 g\3 gs\3 a\3 ~ a\3 f\4 d\4 c\5 |
  bf,8.\5 d16\4 <bf\3 d'\2>8 bf,\5 |
  c8.\5 g16\3 <bf\3 e'\1>8 c\5 | f,8.\6 a16\3 <c'\2 f'\1>8 c\5 |
    f16\4 g\3 gs\3 a\3 ~ a8\3 f\4 |
    e8.\4 a16\3 <c'\2 e'\1>8 c\5 |
    e,8.\6 gs16\3 <b\2 e'\1>8 e\4 |
    a,8.\5 e16\4 <a\3 c'\2>8 c\5 |
    f16\4 g\3 gs\3 a\3 ~ a\3 f\4 d\4 c\5 |
  bf,8.\5 d16\4 <bf\3 d'\2>8 bf,\5 |
  c8.\5 g16\3 <bf\3 e'\1>8 c\5 | f,8.\6 a16\3 <c'\2 f'\1>8 ef\4 |
    d16\4 f\4 bf\3 d'\2 ~ d'8\2 df'\2 |
    c'16\2 c'8\2 b16\2 ~ b8\2 b\2 |
    c8.\5 g16\3 <bf\3 e'\1>4 |
    f8.\4 c16\5 f,8\6 c\5 |
  f16\4 g\3 gs\3 a\3 ~ a\3 f\4 d\4 c\5 |
  bf,8.\5 d16\4 <bf\3 d'\2>8 bf,\5 |
  c8.\5 g16\3 <bf\3 e'\1>8 c\5 | f,8.\6 a16\3 <c'\2 f'\1>8 c\5 |
    f16\4 g\3 gs\3 a\3 ~ a8\3 f\4 |
    e8.\4 a16\3 <c'\2 e'\1>8 c\5 |
    e,8.\6 gs16\3 <b\2 e'\1>8 e\4 |
    a,8.\5 e16\4 <a\3 c'\2>8 c\5 |
    f16\4 g\3 gs\3 a\3 ~ a\3 f\4 d\4 c\5 |
  bf,8.\5 d16\4 <bf\3 d'\2>8 bf,\5 |
  c8.\5 g16\3 <bf\3 e'\1>8 c\5 | f,8.\6 a16\3 <c'\2 f'\1>8 ef\4 |
    d16\4 f\4 bf\3 d'\2 ~ d'8\2 df'\2 |
    c'16\2 c'8\2 b16\2 ~ b8\2 b\2 |
    c8.\5 g16\3 <bf\3 e'\1>4 |
    f8.\4 c16\5 f,8\6 af,\6 |
  g,8.\6 g16\3 <bf\3 c'\2 e'\1>8 c\5 |
  g,8.\6 g16\3 <bf\3 c'\2 e'\1>8 c\5 |
  f,8.\6 a16\3 <c'\2 f'\1>8 c\5 | f,8.\6 a16\3 <d'\2 f'\1>8 fs,\6 |
    g,8.\6 g16\3 <bf\3 c'\2 e'\1>8 c\5 |
  g,8.\6 g16\3 <bf\3 c'\2 e'\1>8 c\5 |
  f,8.\6 a16\3 <c'\2 f'\1>8 c\5 | f,8.\6 a16\3 <c'\2 f'\1>8 af,\6 |
    g,8.\6 g16\3 <bf\3 c'\2 e'\1>8 c\5 |
  g,8.\6 g16\3 <bf\3 c'\2 e'\1>8 c\5 |
  f,8.\6 a16\3 <c'\2 f'\1>8 c\5 | f,8.\6 a16\3 <d'\2 f'\1>8 a\3 |
    bf,8.\5 b,16\5 <d\4 f'\1>8 b,\5 |
    c8.\5 f16\4 ef\4 d8\4 df16\5 |
    c8.\5 g16\3 <bf\3 e'\1>8 c\5 |
    f8.\4 c16\5 f,8\6 af,\6 |
  g,8.\6 g16\3 <bf\3 c'\2 e'\1>8 c\5 |
  g,8.\6 g16\3 <bf\3 c'\2 e'\1>8 c\5 |
  f,8.\6 a16\3 <c'\2 f'\1>8 c\5 | f,8.\6 a16\3 <d'\2 f'\1>8 fs,\6 |
    g,8.\6 g16\3 <bf\3 c'\2 e'\1>8 c\5 |
  g,8.\6 g16\3 <bf\3 c'\2 e'\1>8 c\5 |
  f,8.\6 a16\3 <c'\2 f'\1>8 c\5 | f,8.\6 a16\3 <c'\2 f'\1>8 af,\6 |
    g,8.\6 g16\3 <bf\3 c'\2 e'\1>8 c\5 |
  g,8.\6 g16\3 <bf\3 c'\2 e'\1>8 c\5 |
  f,8.\6 a16\3 <c'\2 f'\1>8 c\5 | f,8.\6 a16\3 <d'\2 f'\1>8 a\3 |
    bf,8.\5 b,16\5 <d\4 f'\1>8 b,\5 |
    c8.\5 f16\4 ef\4 d8\4 df16\5 |
    c8.\5 g16\3 <bf\3 e'\1>8 c\5 |
    <f,\6 c\5 f\4 a\3 c'\2 f'\1>4. r8 |
  \bar "|."
}
duo = \new StaffGroup <<
  \new Staff \with { instrumentName = "Piano" midiInstrument = "acoustic grand" } {
    \time 2/4
    \introRHnotes
    \partOneRHnotes \partTwoRHnotes \partThreeRHnotes
    \partFourRHnotes \partFiveRHnotes
  }
  \new TabStaff \with { instrumentName = "Guitar" midiInstrument = "acoustic guitar (nylon)" } \guitar
>>
\score { \duo \layout { } }
\score { \duo \midi { \tempo 4 = 66 } }
