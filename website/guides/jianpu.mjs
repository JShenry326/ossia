import { action, example, exchange, text } from './dialogue.mjs';

export default example(
  'sheet-music-to-jianpu',
  'bach-bwv-846-jianpu',
  text('把巴赫《C 大调前奏曲》转成简谱', 'Bach’s Prelude in C major in numbered notation'),
  text(
    '保留钢琴双手声部，另存一份简谱，再和原谱逐音比对。',
    'Keep both piano hands in a separate numbered score and compare its playback with the original note by note.',
  ),
  [
    exchange(
      text('找到原谱', 'Locate the original'),
      text(
        '/ossia 把巴赫《C 大调前奏曲》BWV 846 转成简谱，另存一份。',
        '/ossia Make a separate numbered score of Bach’s Prelude in C major, BWV 846.',
      ),
      action(
        'ossia_list',
        text('在曲库中查找 BWV 846', 'Located BWV 846 in the library'),
        text(
          '按作品编号找到这首前奏曲，选用双手钢琴谱。',
          'Located the prelude by catalogue number and selected the two-hand piano score.',
        ),
      ),
      text(
        '我会把左右手分开排，保留原来的节奏和音区。转好以后用原谱做参照，检查有没有漏音或错八度。',
        'I’ll keep the hands separate and preserve their rhythms and registers. Then I’ll compare playback with the original to catch missing notes or octave errors.',
      ),
    ),
    exchange(
      text('核对简谱', 'Verify the numbered score'),
      null,
      action(
        'ossia_import',
        text('将简谱导入为新乐谱', 'Imported a separate numbered score'),
        text(
          '用新的标题保存双手简谱，以原钢琴谱作为播放比对的参照。',
          'Imported the two-hand numbered version under a new title with the piano score as the playback reference.',
        ),
      ),
      action(
        'ossia_job',
        text('读取逐音比对结果', 'Read the note comparison'),
        text(
          '检查音高、起音位置和时值。八度点写错会造成音高差异。',
          'Checked pitch, onset and duration. A misplaced octave dot would change the pitch.',
        ),
      ),
      text(
        '简谱已经建好了，共两页、35 小节。左右手合计 549 个演奏音符，音高、起音位置和时值都与原谱一致。原来的五线谱还在曲库里。',
        'The new score spans 35 measures on two pages. All 549 notes across both hands match the original in pitch, onset and duration. The staff version is still in your library.',
      ),
    ),
  ],
);
