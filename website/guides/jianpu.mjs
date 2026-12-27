export default {
  slug: 'sheet-music-to-jianpu',
  example: 'jianpu',
  setupStep: 1,
  setup: 'agent',
  zh: {
    title: '把五线谱转成简谱',
    summary:
      '从已保存的五线谱另存一份简谱。选择需要的声部，确定调号，再用播放核对八度、节奏和旋律。',
    prompt:
      '请用 Ossia 把当前保存的五线谱转成简谱，另存为新乐谱，保留原谱。先说明调号、拍号和声部分配，保持实际音高、八度、起音和时值。遇到无法直接对应的记号，请列出所在小节和处理方式。',
    caption: '在 Ossia 中查看转换后的数字简谱',
    steps: [
      [
        '确定要转换的版本',
        '打开要使用的五线谱，让 Agent 确认曲名和保存版本。如果手里只有照片或 PDF，先完成识谱与校对。错音一旦带入简谱，单看数字往往很难找到原因。',
      ],
      [
        '选定旋律或全部声部',
        '想跟唱，可以只保留主旋律和歌词。需要双手练习，就说清楚左右手都要，并要求分行保留声部。旋律有时会换到低音谱表，遇到这种情况，指出交接的小节。',
      ],
      [
        '确认数字 1 对应的音',
        '例如原曲是 G 大调，保持原调时可以用 1=G 表示。数字 1 对应 G，数字 5 对应 D。请 Agent 同时标出换调的位置，并说明临时升降号的处理。只改变记谱方式时，前后播放的实际音高应当相同。',
      ],
      [
        '分两遍核对',
        '第一遍看数字上下的八度点，对照原谱的最高音、最低音和大跳。第二遍看减时线、增时线、附点、休止和延音线。遇到弱起时，检查第一小节的时值有没有被补成完整一小节。',
      ],
      [
        '另存并对照播放',
        '把简谱保存成新乐谱，分别播放两份谱子的同一段。对比第一拍、长音结束和声部进入的时刻。确认一致后导出 PDF，检查换行后八度点和歌词有没有碰在一起。',
      ],
    ],
    issue: '数字看起来对，为什么听起来差了一个八度？',
    fix: '先找第一个听起来不同的音，比较它和原谱的实际音高。如果只差八度，检查数字上方或下方的点以及谱号变化。若整段相差固定音程，再检查调号和是否误做了移调。',
    follow:
      '请对照原谱和简谱的第 5 到第 8 小节，逐个核对主旋律的实际音高、八度和时值。只修正简谱，保留原谱，并列出修正前后的差异。',
  },
  en: {
    title: 'Convert staff notation to jianpu',
    summary:
      'Save a numbered score alongside the original. Choose the parts, establish the key and compare playback to check octave marks, rhythm and melody.',
    prompt:
      'Use Ossia to convert the current saved staff score to jianpu. Save it as a new score and keep the original. Identify the key, meter and parts first. Preserve sounding pitches, octaves, attacks and durations. List any symbols that need special handling and their measures.',
    caption: 'The converted score in jianpu, or numbered notation',
    steps: [
      [
        'Confirm the source version',
        'Open your staff score and ask the agent to confirm the title and saved version. For a photo or PDF, transcribe and proofread first. A wrong note is harder to trace once it appears as a number.',
      ],
      [
        'Choose the melody or all voices',
        'For singing, keep just the melody and lyrics. For two-hand practice, ask for separate lines for the right and left hands. If the melody moves to the lower staff, identify the measure where it changes hands.',
      ],
      [
        'Establish what 1 means',
        'In G major, use 1=G to keep the original key. The number 1 represents G and 5 represents D. Ask the agent to mark changes of key and explain any accidentals. The sounding pitches should stay the same when you change notation alone.',
      ],
      [
        'Check in two passes',
        'First check octave dots above and below the numbers against the highest and lowest notes and any large leaps. Then review underlines, extension dashes, dotted rhythms, rests and ties. If the piece has a pickup, make sure it was not padded to a full measure.',
      ],
      [
        'Save a copy and compare playback',
        'Save the numbered version as a new score. Play the same passage in both scores and compare downbeats, releases of long notes and voice entries. Export a PDF and check for collisions between octave dots and lyrics after line breaks.',
      ],
    ],
    issue: 'Why does the melody sound an octave away?',
    fix: 'Find the first mismatch and compare its sounding pitch with the original. For an octave difference, check the dots and any change of clef. If the entire phrase is displaced by another interval, check the key and look for an unintended transposition.',
    follow:
      'Compare measures 5 through 8 in the original and the jianpu score. Check the sounding pitch, octave and duration of each melody note. Edit only the jianpu copy and list what changed.',
  },
};
