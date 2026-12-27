import { action, example, exchange, text } from './dialogue.mjs';

export const guitar = example(
  'guitar-tab',
  'air-on-the-g-string',
  text('把巴赫《G 弦上的咏叹调》改编成吉他六线谱', 'Bach’s Air on the G String for solo guitar'),
  text(
    '从管弦乐总谱里选出旋律和低音，给一把标准调弦的吉他编一份五线谱和六线谱对照谱。',
    'Take the melody and bass from the orchestral score and arrange them for one guitar in standard tuning, with staff notation and tab.',
  ),
  [
    exchange(
      text('选取声部', 'Choose the parts'),
      text(
        '/ossia 想用一把吉他弹巴赫《G 弦上的咏叹调》。能用标准调弦，配上六线谱吗？',
        '/ossia I’d like to play Bach’s Air on the G String on one guitar. Can you use standard tuning and include tab?',
      ),
      text(
        '我用的是巴赫协会 1885 年版第 31 卷第 54–55 页。这段咏叹调是 BWV 1068 的第二乐章。先看第一小提琴唱的主旋律，再看下面的通奏低音。',
        'I’m working from pages 54–55 of the 1885 Bach-Gesellschaft edition, volume 31. The Air is the second movement of BWV 1068. I’ll start with the first violin melody and the continuo line underneath it.',
      ),
      text(
        '我会保留 D 大调，把第一小提琴的旋律降一个八度。低音部分做些简化，好让一双手能兼顾两条线。',
        'I’ll keep D major, bring the first violin down an octave and simplify the bass so one player can cover both lines.',
      ),
    ),
    exchange(
      text('查看对照谱', 'Review the paired notation'),
      null,
      action(
        'ossia_read_source',
        text('查看五线谱和六线谱的声部', 'Inspected the staff and tab parts'),
        text(
          '两行谱表共用同一份吉他编配。上方五线谱显示音高和节奏，下方六线谱显示对应的弦和品位。',
          'Both staves use the same guitar arrangement. The upper staff shows pitch and rhythm, and the tab below shows the corresponding strings and frets.',
        ),
      ),
      action(
        'ossia_layout',
        text('查看两页谱面', 'Reviewed the two-page layout'),
        text(
          '每组五线谱下方紧跟一行六线谱，可以上下对照。',
          'Each staff is paired with its tab directly below so the two can be read together.',
        ),
      ),
      text(
        '吉他独奏版排好了，共两页，使用标准调弦。试弹时可以先跟着上面的谱子哼旋律，再对照下面的品位把低音加进来。',
        'The two-page solo is ready in standard tuning. Try humming the melody from the upper staff first, then follow the frets below to add the bass.',
      ),
    ),
  ],
);

export const transpose = example(
  'transpose-to-g-major',
  'auld-lang-syne',
  text('把《友谊地久天长》从 F 大调移到 G 大调', 'Moving Auld Lang Syne from F major to G major'),
  text(
    '从一份早期印本出发，给苏格兰民歌移调，配上第一段和副歌的歌词，再加一行指弹吉他伴奏。',
    'Start with an early print of the Scottish song, transpose the tune and pair the first verse and refrain with fingerpicked guitar.',
  ),
  [
    exchange(
      text('确认原调', 'Identify the original key'),
      text(
        '/ossia 这份《友谊地久天长》是什么调？我想唱 G 大调。',
        '/ossia What key is this copy of Auld Lang Syne in? I’d like to sing it in G major.',
      ),
      text(
        '这是美国国会图书馆收藏的早期印本，由 G. Willig 于 1820 年前在费城出版。旋律是 F 大调，往上移一个全音就是 G 大调。',
        'This early print in the Library of Congress was published by G. Willig in Philadelphia before 1820. The tune is in F major. Moving it up a whole step takes it to G major.',
      ),
    ),
    exchange(
      text('整理弹唱谱', 'Prepare the song sheet'),
      text(
        '再给我加一行吉他伴奏，第一段和副歌的歌词也放上去。',
        'Add a guitar part and include the words for the first verse and the refrain.',
      ),
      text(
        '我会把旋律里的装饰音简化一下，把音符时值写成原来的两倍，再配一条指弹伴奏。这两处记谱调整和移调是分开做的。',
        'I’ll simplify the ornaments, double the written note values and add a fingerpicked accompaniment. The changes to the notation are separate from the change of key.',
      ),
      action(
        'ossia_read_source',
        text('查看 G 大调弹唱谱', 'Inspected the G major arrangement'),
        text(
          '旋律下方配有罗伯特·彭斯的歌词，吉他用单独的六线谱表示，和弦标记在旋律上方。',
          'Robert Burns’s words sit below the tune, with a separate tab staff for guitar and chord symbols above the melody.',
        ),
      ),
      action(
        'ossia_layout',
        text('查看歌词与伴奏的排版', 'Reviewed lyrics and accompaniment'),
        text(
          '第一段和副歌的旋律、歌词、和弦与吉他伴奏排在同一页。',
          'The tune, words, chord symbols and guitar part for the verse and refrain fit on one page.',
        ),
      ),
      text(
        'G 大调版已经排成一页了。你可以先看上面的旋律试唱，再照着下方的六线谱加上伴奏。',
        'The G major version is ready on one page. Try singing the upper line first, then add the guitar part from the tab below.',
      ),
    ),
  ],
);
