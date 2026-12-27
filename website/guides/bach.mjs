import { action, example, exchange, text } from './dialogue.mjs';

export const bach = example(
  'bach-bwv-208',
  'bach-bwv-208',
  text('找到并导入巴赫《羊儿可以安静地吃草》', 'Finding Bach’s Sheep May Safely Graze'),
  text(
    '从 BWV 208 定位到第九曲，检查导入的总谱是否包含人声、器乐和歌词。',
    'Identify the ninth movement of BWV 208 and check the voices, instruments and lyrics in the imported score.',
  ),
  [
    exchange(
      text('确认曲目', 'Identify the movement'),
      text(
        '/ossia 帮我建一份巴赫《羊儿可以安静地吃草》的谱子，BWV 208。',
        '/ossia Make me a score of Bach’s Sheep May Safely Graze, BWV 208.',
      ),
      action(
        'ossia_list',
        text('按曲名和编号查找乐谱', 'Searched the library by title and catalogue number'),
        text('曲库里没有找到这首咏叹调。', 'No matching aria was found in the library.'),
      ),
      text(
        'BWV 208 是整部康塔塔的编号。你要的是第九曲。我找到了 Mutopia 的总谱，里面有两支笛子、女高音和通奏低音，我会把德文歌词一起保留。',
        'BWV 208 refers to the whole cantata. You’re after the ninth movement. I found a Mutopia score for two flutes, soprano and continuo. I’ll keep the German lyrics too.',
      ),
    ),
    exchange(
      text('检查总谱', 'Check the full score'),
      null,
      action(
        'ossia_import',
        text('导入第九曲总谱', 'Imported the ninth movement'),
        text(
          '将这首咏叹调单独存入曲库，生成谱面和播放数据。',
          'Added the aria as its own score and generated notation and playback.',
        ),
      ),
      action(
        'ossia_layout',
        text('查看分页和谱表', 'Inspected pages and staves'),
        text(
          '检查总谱的页数及首页声部排列。',
          'Checked pagination and the order of parts on the first page.',
        ),
      ),
      text(
        '已保存，共 40 小节、四页。首页的声部和歌词都在，末尾也保留了 Da Capo。还没确认播放时会不会自动从头反复。',
        'Saved. The score has 40 measures across four pages. The parts and lyrics are in place on page one. The Da Capo marking is there, though I haven’t checked whether playback follows it automatically.',
      ),
    ),
  ],
);

export const duet = example(
  'piano-four-hands',
  'bach-bwv-208-duet',
  text('把巴赫的咏叹调改编成钢琴四手连弹', 'Bach’s aria for piano four hands'),
  text(
    '一架钢琴、两位演奏者。怎样分配两条笛声、歌唱旋律和低音线？',
    'One piano and two players. Where do the two flute lines, the vocal melody and the bass go?',
  ),
  [
    exchange(
      text('读取原曲', 'Read the original'),
      text(
        '/ossia 把《羊儿可以安静地吃草》改成四手连弹，原谱留着。',
        '/ossia Arrange Sheep May Safely Graze for piano four hands. Keep the original.',
      ),
      action(
        'ossia_read_source',
        text('查看原曲的四条声部', 'Read the four original parts'),
        text(
          '从曲库中的总谱找出两条笛声、女高音旋律、通奏低音和反复记号。',
          'Identified the two flute parts, soprano, continuo and repeat markings in the library score.',
        ),
      ),
      text(
        '这四条线可以交给四只手。先让 Primo 在高音区接两条笛声，Secondo 在下面弹唱段和低音。两个人各看一组双手谱表。',
        'There are four lines for four hands. I’ll start with the flutes in the upper register for Primo, with Secondo covering the vocal line and bass below. Each player gets a pair of staves.',
      ),
    ),
    exchange(
      text('查看四手联弹谱', 'Review the duet'),
      null,
      action(
        'ossia_import',
        text('另存四手连弹版', 'Imported a separate duet'),
        text(
          '将 Primo 和 Secondo 写进同一份新谱，保留原作的从头反复。',
          'Combined Primo and Secondo in a separate score with the original Da Capo marking.',
        ),
      ),
      action(
        'ossia_layout',
        text('检查首页的两组谱表', 'Checked both pairs of staves'),
        text(
          '检查首页上两位演奏者的谱表分组和纵向间距。',
          'Checked the grouping and vertical spacing of both players’ staves on the first page.',
        ),
      ),
      text(
        '四手版共四页，已经可以试听。还没有两个人一起试弹过。合练时先看两个人的手在中音区会不会挤在一起。',
        'The four-page duet is ready to play back. Two pianists haven’t tried it together yet. At the first rehearsal, check where your hands meet in the middle register.',
      ),
    ),
  ],
);

export const harmony = example(
  'bach-harmony',
  'bach-bwv-846-harmony',
  text('为巴赫《C 大调前奏曲》标记和声', 'Marking harmony in Bach’s Prelude in C major'),
  text(
    '看低音和分解和弦如何配合，在谱面上加和弦标记，并验证回放没有改变。',
    'Read the bass against the broken chords, add chord symbols and verify that playback stays the same.',
  ),
  [
    exchange(
      text('分析和声', 'Analyze the harmony'),
      text(
        '/ossia 给 BWV 846 这首前奏曲标一下和声。',
        '/ossia Mark the harmony in the BWV 846 prelude.',
      ),
      action(
        'ossia_read_source',
        text('查看低音与分解和弦', 'Read the bass and broken chords'),
        text(
          '原谱共 35 小节，没有和弦标记。把分散在不同拍位的音放在一起看。',
          'The 35 measures have no chord symbols. Read notes spread across the beat as a group.',
        ),
      ),
      text(
        '我会先找低音，再看上方反复出现的音。遇到经过音，先看它往哪里走，免得把旋律经过的每个音都当成换了和弦。',
        'I’ll start with the bass and look at which notes recur above it. I’ll follow passing notes to their destinations before deciding where the harmony changes.',
      ),
    ),
    exchange(
      text('验证标记', 'Verify the markings'),
      null,
      action(
        'ossia_write_source',
        text('添加和弦标记', 'Added chord symbols'),
        text(
          '将和弦符号单独排在谱表上方，保留原来的钢琴声部。',
          'Placed symbols above the staff and kept the original piano voices.',
        ),
      ),
      action(
        'ossia_check',
        text('与上一版逐音比对', 'Compared playback with the previous version'),
        text(
          '以未标记的版本为参照，检查音高、起音时间与时值。',
          'Compared pitch, onset and duration with the unmarked version.',
        ),
      ),
      text(
        '35 小节都标好了，已保存新版本。两页谱面都看过了，549 个音符的播放数据与上一版一致。碰到持续低音的地方，可以试着换一种和声解释。',
        'I saved a new version with all 35 measures marked. Both pages have been checked and all 549 notes play as before. There’s room for another reading where the bass holds through a change of harmony.',
      ),
    ),
  ],
);
