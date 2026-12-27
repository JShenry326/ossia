const text = (zh, en) => ({ zh, en });
const action = (tool, label, detail) => ({ tool, label, detail });
const image = (file, width, height, label, focus) => ({ file, width, height, label, focus });

const scan = image('scan', 1829, 382, text('1888 年版第一行', 'First system of the 1888 edition'));
const original = image('detail', 836, 540, text('原谱', 'Original'), 61);
const draft = image('audiveris', 756, 480, text('识别初稿', 'Draft'), 60);
const corrected = image('corrected', 756, 480, text('校对后', 'Corrected'), 62);
const edition = image(
  'reference',
  1824,
  400,
  text('官网校订版第一行', 'First system of the published edition'),
);

export default {
  slug: 'pdf-to-sheet-music',
  example: 'import-pdf',
  score: 'fur-elise',
  zh: {
    title: '从 PDF 到乐谱：贝多芬《致爱丽丝》',
    summary: '用本地 Audiveris 试读一页扫描谱，再对照原谱校正。',
  },
  en: {
    title: 'From PDF to score: Beethoven’s Für Elise',
    summary:
      'Read a scanned page with Audiveris locally, then check and correct the draft against the original.',
  },
  rounds: [
    {
      title: text('查看原谱', 'Inspect the scan'),
      prompt: text(
        '/ossia 帮我把这份《致爱丽丝》转成能编辑的谱子。先用本地识别试一下第一页。',
        '/ossia Can you turn this scan of Für Elise into an editable score? Try the first page locally.',
      ),
      attachment: 'Für Elise.pdf',
      blocks: [
        text(
          '我先看看第一页从哪儿起，再查一下 Ossia 里有哪些本地识谱服务。',
          'I’ll check where the music starts and see which local recognition services are available in Ossia.',
        ),
        action(
          'ossia_guide',
          text('查看 PDF 转谱流程', 'Checked the PDF workflow'),
          text(
            '读取 Ossia 的导入说明。先转换一页查看草稿，确认前不写入曲库。',
            'Read the Ossia import guide. Preview a single page before adding anything to the library.',
          ),
        ),
        action(
          'ossia_model_services',
          text('检查本地识谱服务', 'Checked local recognition services'),
          text(
            '本次使用 Audiveris 和 Copisteria。两个服务都在本机运行。',
            'Audiveris and Copisteria both ran locally for this example.',
          ),
        ),
        text(
          '这份 PDF 一共三页。第一页就是正文，印刷页码是 354。开头的两个音在第一条小节线之前，等会儿要检查它们有没有被算进第一小节。',
          'All three pages contain music. The first is numbered 354. Two notes come before the first barline, so I’ll check that they stay outside the first full measure.',
        ),
        { gallery: [scan, original] },
      ],
    },
    {
      title: text('检查识别初稿', 'Inspect the draft'),
      blocks: [
        action(
          'ossia_convert',
          text('用 Audiveris 识别第一页', 'Transcribed page 1 with Audiveris'),
          text(
            '输入为从 PDF 单独提取的第 354 页。已生成 LilyPond 草稿，等待确认，尚未导入曲库。',
            'Input was printed page 354 extracted from the PDF. The LilyPond draft awaits confirmation and has not been imported.',
          ),
        ),
        action(
          'ossia_job',
          text('读取识别结果和警告', 'Read the result and warnings'),
          text(
            '第 11–15、25、26、31 小节的总时值超出拍号。第 12、13、33–35 小节还有同音重叠，可能影响回放时值。',
            'Measures 11–15, 25, 26 and 31 exceed the meter. Overlapping pitches in measures 12, 13 and 33–35 may affect playback durations.',
          ),
        ),
        text(
          '初稿出来了。弱起的两个音都在，但紧接着的旋律里多了一个和弦。看圈出来的地方，C 和 D 共用一根符干，播放时会一起响。',
          'The pickup is intact, but a chord has appeared in the melody. In the circled spot, C and D share a stem and sound together.',
        ),
        { images: [draft] },
        text(
          '这一页还有 8 个小节的时值超出了 3/8。我先保留草稿，没把它放进曲库。',
          'Eight measures also run longer than 3/8. I’ve kept this as a draft outside the library.',
        ),
      ],
    },
    {
      title: text('对照原谱校对', 'Correct the opening'),
      prompt: text(
        '开头应该是单音吧？放大原谱看一下，先把这句改好。',
        'Shouldn’t that be a single note? Zoom in and fix the opening first.',
      ),
      blocks: [
        text(
          '放大后能看清，第一条小节线右边的第二个音只有一个符头，左边是升号。我再用另一种识谱服务读同一页，看看这个位置的结果。',
          'The enlarged scan shows just one notehead with a sharp to its left. It’s the second note after the barline. I’ll check the same spot with another recognizer.',
        ),
        action(
          'ossia_convert',
          text('用 Copisteria 复核同一页', 'Rechecked the page with Copisteria'),
          text(
            '同一份单页 PDF，使用本地 Copisteria 转换。对照两份草稿的播放数据，Audiveris 在此处有两个音，Copisteria 只有一个升 D。',
            'Converted the same single-page PDF locally. Playback data shows two notes here in the Audiveris draft and a single D♯ in the Copisteria draft.',
          ),
        ),
        text(
          'Copisteria 读出的也是升 D。我把初稿里的 C、D 和弦改成了单音升 D，补上同一小节后面的还原号，也恢复了弱起处的 pp，去掉了多余的连线。',
          'Copisteria also read D♯. I replaced the C–D chord with D♯, restored the natural later in the bar and the pp at the pickup, and removed an extra slur.',
        ),
        { images: [original, draft, corrected] },
      ],
    },
    {
      title: text('验证回放', 'Check playback'),
      blocks: [
        text(
          '重新编译后，我把弱起和第一个完整小节的播放数据与官网校订版逐音比对。',
          'I recompiled the passage and compared the pickup and first full measure with the published edition, note by note.',
        ),
        {
          local: true,
          tool: 'playback-fixture',
          label: text('本地编译并核对回放', 'Compiled and checked playback locally'),
          detail: text(
            '用 Ossia 的本地编译工具生成谱面和播放数据，再用校验脚本以十六分音符为单位比较起音位置和时值。',
            'Rendered the score and playback data with Ossia’s local build tool. A verification script compared onsets and durations in sixteenth-note units.',
          ),
        },
        {
          table: [
            [text('检查项', 'Check'), text('结果', 'Result')],
            [
              text('核对范围', 'Passage'),
              text('弱起 2 个音，第 1 小节 6 个音', '2 pickup notes and 6 notes in measure 1'),
            ],
            [text('音高', 'Pitch'), text('8 个音全部一致', 'All 8 pitches match')],
            [
              text('起音位置与时值', 'Onsets and durations'),
              text('换算到同一速度后全部一致', 'All match after tempo normalization'),
            ],
          ],
        },
        text(
          '这次只校对了开头这 8 个音。下面是另行校订的全曲，可以打开试听。',
          'Only these eight notes were checked in this run. You can listen to the separately edited full score below.',
        ),
        { images: [edition], result: true },
      ],
    },
  ],
};
