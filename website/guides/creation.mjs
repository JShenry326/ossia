import { action, example, exchange, text } from './dialogue.mjs';

export const melody = example(
  'melody-and-accompaniment',
  'evening-glimmer',
  text('为《晚风里的微光》写钢琴伴奏', 'Writing a piano part for Glimmer in the Evening Breeze'),
  text(
    '从一段长笛旋律开始，先标出和弦，再把和弦写成能和长笛一起演奏的钢琴声部。',
    'Start with a flute melody, add chord symbols and turn the chords into a piano part that plays alongside the flute.',
  ),
  [
    exchange(
      text('写一段旋律', 'Write a melody'),
      text('/ossia 写一段优美的旋律。', '/ossia Write a lyrical melody.'),
      action(
        'ossia_import',
        text('新建《晚风里的微光》', 'Created Glimmer in the Evening Breeze'),
        text(
          '将 16 小节的长笛旋律导入乐谱库，生成谱面和播放数据。',
          'Imported the 16-bar flute melody into the library and generated the score and playback.',
        ),
      ),
      text(
        '我给它取名叫《晚风里的微光》。用长笛轻轻吹出旋律，G 大调，6/8 拍。你可以先听听这 16 小节。',
        'I called it Glimmer in the Evening Breeze. A flute carries the melody softly in G major and 6/8 time. All 16 bars are ready to play.',
      ),
    ),
    exchange(
      text('标注和弦', 'Add chord symbols'),
      text(
        '给旋律配和声，标在谱子上。别排得太挤。',
        'Harmonize the melody and mark the chords on the score. Give the music a bit of breathing room.',
      ),
      action(
        'ossia_write_source',
        text('在旋律上方标出和弦', 'Added chord symbols above the melody'),
        text(
          '逐小节写入和弦标记，保留长笛声部。',
          'Added chord symbols measure by measure, leaving the flute part intact.',
        ),
      ),
      action(
        'ossia_layout',
        text('检查分行', 'Checked line breaks'),
        text('16 小节分成四行，每行四小节。', 'The 16 bars fit on four systems of four bars each.'),
      ),
      text(
        '新版本保存好了。现在能看到和弦了，不过播放时还只听得到长笛。要听到和声，还得给伴奏写出实际演奏的音符。',
        'I saved the new version. You can see the chord symbols, but you’ll still hear just the flute. To hear the harmony, we need to write out the accompaniment.',
      ),
    ),
    exchange(
      text('加入钢琴', 'Add piano'),
      text('那就加个伴奏声部吧。', 'Let’s add an accompaniment, then.'),
      text(
        '我会用钢琴把和弦拆开弹，让伴奏跟着 6/8 拍轻轻起伏，给长笛留出空间。',
        'I’ll break the chords into a gently rocking piano pattern in 6/8, leaving room for the flute.',
      ),
      action(
        'ossia_write_source',
        text('写入钢琴伴奏', 'Wrote the piano accompaniment'),
        text(
          '在长笛下方加一行钢琴谱表，按上方的和弦编写分解和弦伴奏。',
          'Added a piano staff below the flute and wrote broken chords following the symbols above the melody.',
        ),
      ),
      text(
        '看第一行，长笛在第四小节停下来换气时，钢琴还在继续。你可以从这里听听两个声部是怎么衔接的。',
        'Look at the first line. When the flute pauses for breath in bar 4, the piano keeps moving. Try listening there to hear how the two parts fit together.',
      ),
    ),
  ],
);

export const piano = example(
  'original-piano',
  'light-in-the-window',
  text('打磨一首 16 小节的原创钢琴曲', 'Refining a 16-bar piano miniature'),
  text(
    '从一个安静的游戏场景出发，为《A Light in the Window》调整旋律高点、力度、调性和速度。',
    'Start with a quiet scene from a game and shape the melodic peak, dynamics, key and tempo of A Light in the Window.',
  ),
  [
    exchange(
      text('写出初稿', 'Write the first draft'),
      text(
        '/ossia 帮我写一首适合中级水平的钢琴小曲，像独立游戏里一个安静的场景，温暖、有点怀旧，又带着希望。左手要流动，右手旋律简单好记。16 小节左右，加上标题、速度和力度。',
        '/ossia Write about 16 bars for an intermediate pianist. Imagine a quiet scene in an indie game, warm and a little nostalgic, but hopeful. Give the left hand a flowing accompaniment and the right hand a simple, memorable tune. Include a title, tempo and dynamics.',
      ),
      action(
        'ossia_import',
        text('新建《A Light in the Window》', 'Created A Light in the Window'),
        text(
          '将钢琴曲导入乐谱库。初稿共 16 小节，排在一页上，已生成播放数据。',
          'Imported the piano piece into the library. The first draft fits on one page with playback available for all 16 bars.',
        ),
      ),
      text(
        '我把它叫作《A Light in the Window》。左手一直轻轻流动，右手的旋律会回来几次。先用行板，每分钟 76 拍，力度从 p 到 mp，最后轻到 pp。',
        'I called it A Light in the Window. The left hand flows underneath a recurring right-hand melody. I’ve marked it Andante at 76 bpm, rising from p to mp and settling back to pp.',
      ),
    ),
    exchange(
      text('突出旋律高点', 'Shape the peak'),
      text(
        '旋律有点平。后半段能不能再推高一点，然后安静下来？',
        'The melody feels a little too even. Can you give it a stronger peak in the second half, then let it settle into a quieter ending?',
      ),
      action(
        'ossia_write_source',
        text('调整第 14 小节和尾声', 'Revised bar 14 and the ending'),
        text(
          '抬高右手旋律，标出 mf，结尾减轻左手伴奏。',
          'Raised the melodic peak in the right hand, marked it mf and lightened the final accompaniment.',
        ),
      ),
      action(
        'ossia_commit',
        text('保存新版本', 'Saved the revision'),
        text(
          '新版仍为一页，可以回放。',
          'The revision fits on one page and is ready for playback.',
        ),
      ),
      text(
        '试着从第 13 小节听起。旋律在第 14 小节推到 mf，接着往下走，最后落到 pp。',
        'Try listening from bar 13. The melody reaches its peak at mf in bar 14, then descends to a pp ending.',
      ),
    ),
    exchange(
      text('改变调性和速度', 'Change key and tempo'),
      text('换成小调，速度再快一点。', 'Change it to a minor key and make it a little faster.'),
      action(
        'ossia_write_source',
        text('改为 C 小调，稍微提速', 'Changed to C minor and raised the tempo'),
        text(
          '将速度从每分钟 76 拍调到 84 拍，保留第 14 小节的力度高点。',
          'Increased the tempo from 76 to 84 bpm, keeping the dynamic peak in bar 14.',
        ),
      ),
      text(
        '现在是 C 小调，♩ = 84。可以对比开头和最后一行，听听同样的左手伴奏在这个速度下还有没有你想要的安静感。',
        'It’s now in C minor at ♩ = 84. Compare the opening with the last line to hear whether the left hand still feels calm at this pace.',
      ),
    ),
  ],
);
