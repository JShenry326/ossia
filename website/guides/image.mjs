import { action, example, exchange, text } from './dialogue.mjs';

export default example(
  'image-to-sheet-music',
  'first-noel',
  text('从一张老谱图片读出《第一个圣诞》', 'Reading The First Noel from a vintage score image'),
  text(
    '对照 1922 年的谱图读出旋律，改编成指弹吉他谱，再检查每个音的弦和品位。',
    'Read the tune from a 1922 score image, arrange it for fingerstyle guitar and check the string and fret assignments.',
  ),
  [
    {
      attachment: {
        name: 'The First Nowell.jpg',
        src: '../../assets/first-noel/nowell.jpg',
        alt: text('《第一个圣诞》1922 年原谱扫描件', '1922 scan of The First Nowell'),
      },
      ...exchange(
        text('查看原图', 'Inspect the image'),
        text(
          '/ossia 帮我读一下这张《第一个圣诞》的谱图，想把它改成指弹吉他独奏。',
          '/ossia Can you read this image of The First Noel and arrange it for fingerstyle guitar?',
        ),
        text(
          '图片来自 1922 年的《Christmas Carols》，标题拼作 The First Nowell。原谱旋律是 C 大调，我会照着图片把旋律记下来，再移到 G 大调配上低音。',
          'The image comes from the 1922 collection Christmas Carols, where the title is spelled The First Nowell. I’ll transcribe the C major tune from the image, move it to G major and add a bass part.',
        ),
      ),
    },
    exchange(
      text('核对弦位和回放', 'Check strings and playback'),
      null,
      action(
        'ossia_read_source',
        text('查看旋律和伴奏的弦位', 'Inspected string assignments'),
        text(
          '分别读取旋律和伴奏的弦号与时值，检查同时发声的音是否占用了同一根弦。',
          'Read string numbers and durations for both parts to check whether simultaneous notes needed the same string.',
        ),
      ),
      text(
        '这版用空弦到第三品就能弹。旋律和伴奏同时响的时候，也没有两个音抢同一根弦。',
        'The arrangement uses open strings through the third fret. Where the melody and accompaniment overlap, no two notes need the same string at once.',
      ),
      action(
        'ossia_evidence',
        text('核对 221 个播放音符', 'Checked 221 playback notes'),
        text(
          '把编配记录中的音高、起音时间和时值与播放数据逐一对照，计入结尾的延长记号。',
          'Compared the arrangement’s pitches, onsets and durations against playback, accounting for the fermata at the end.',
        ),
      ),
      text(
        '两页吉他谱已经排好，221 个播放音符都和这份编配对得上。和原图对照时记得，旋律已经移到 G 大调，下面的伴奏是新配的。',
        'The two-page guitar score is ready. All 221 playback notes match the arrangement. When comparing it with the image, remember that the tune has moved to G major and the accompaniment is new.',
      ),
    ),
  ],
);
