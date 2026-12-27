export default {
  slug: 'image-to-sheet-music',
  example: 'import-image',
  setupStep: 3,
  setup: 'omr',
  zh: {
    title: '把图片转成乐谱',
    summary:
      '把手机拍下的谱页或截图转成可编辑的乐谱。先检查取景和清晰度，再对照原图修正容易看错的符号。',
    prompt:
      '请用 Ossia 读这张乐谱图片，先检查方向、裁切和模糊区域，再按原调和原拍号转写。保留谱表分组、声部和歌词。看不清的记号请指出在第几行、第几小节，需要我补拍哪里。',
    caption: '从乐谱图片转写并核对谱面',
    steps: [
      [
        '拍全一组谱表',
        '把谱页放平，镜头正对纸面，避开书脊阴影和灯光反射。画面左侧要保留谱号、调号和拍号，右侧保留最后一条小节线。钢琴谱要让同一行的左右手同时入镜。',
      ],
      [
        '检查最小的记号',
        '放大照片，看看附点、升降号和连线的两端是否能分辨。若一张图拍不清整页，先保留全页作定位，再补拍局部。给两张图标明“全页”和“第 2 行细节”，防止局部被当成下一行重复录入。',
      ],
      [
        '选择读谱方式',
        '在“模型服务 → 乐谱识别”中启用本地服务或配置在线服务。在线识别会上传原图。也可以把图片交给能读图的 Agent 直接转写。手写谱、斜拍和遮挡都可能影响结果，先检查一行再继续。',
      ],
      [
        '逐行对照原图',
        '沿每条谱线检查音头位置，再看符尾、附点和临时变音记号。遇到两个声部共用一行时，分别核对符干向上和向下的音符。若有歌词，检查延长线和一字多音的位置。',
      ],
      [
        '修正并复听',
        '用行号、小节和拍位告诉 Agent 哪里需要修改。让它保存后重新打开，播放改动小节及前后一小节。如果需要纸质谱，导出 PDF，检查歌词和连线是否被截断。',
      ],
    ],
    issue: '局部放大后还是看不清，怎么办？',
    fix: '补拍时把存疑位置前后各一小节也拍进去，保留同一行的谱号信息。若原稿本身有涂改，说明你能确认的部分，其余先保留为待核对项。',
    follow:
      '第二张照片是第 2 行第 3 小节的细节。请核对高音谱表第 2 拍的临时变音记号和附点，只修正这一小节，别把补拍图重复录入。',
  },
  en: {
    title: 'Read sheet music from a photo or image',
    summary:
      'Turn a phone photo or screenshot into an editable score. Check framing and focus first, then compare small symbols with the original image.',
    prompt:
      'Use Ossia to read this score image. Check orientation, cropping and blur before transcribing in the original key and meter. Keep staff groupings, voices and lyrics. Identify unclear marks by system and measure, and tell me where you need a closer photo.',
    caption: 'Checking a transcription against a score image',
    steps: [
      [
        'Capture a complete system',
        'Lay the page flat and hold the camera parallel to it. Avoid shadows near the binding and glare on the paper. Include the clefs, key and time signatures on the left and the last barline on the right. For piano, keep both hands in the same shot.',
      ],
      [
        'Inspect the smallest marks',
        'Zoom in until you can distinguish dots, accidentals and the ends of slurs. If the whole page lacks detail, keep it as a reference and take a close-up. Label the two images “full page” and “detail of system 2” so the same music is not entered twice.',
      ],
      [
        'Choose how to read the image',
        'In Model services → Score transcription, enable a local service or configure an online one. Online recognition uploads the original image. An agent with vision can also attempt a direct transcription. Check a single system first, especially with handwriting, angled photos or missing detail.',
      ],
      [
        'Compare one system at a time',
        'Trace each notehead against the staff lines, then check flags, dots and accidentals. For two voices on one staff, check up-stem and down-stem notes separately. For lyrics, look at extenders and syllables sung over several notes.',
      ],
      [
        'Correct and listen again',
        'Tell your agent the system, measure and beat to change. Ask it to save, reopen and play the corrected measure with one measure on each side. If you need a printed score, export a PDF and check that lyrics and slurs are fully visible.',
      ],
    ],
    issue: 'What if a close-up is still ambiguous?',
    fix: 'Include a measure on either side in a new photo and identify the clef for that system. If the original has handwritten corrections, specify what you can confirm and leave the rest flagged for review.',
    follow:
      'The second photo shows measure 3 of system 2. Check the accidental and dot on beat 2 in the upper staff. Correct only this measure and do not enter the close-up as new music.',
  },
};
