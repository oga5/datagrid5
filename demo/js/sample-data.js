"use strict";
const staff = [
  "佐藤 美咲",
  "山田 健太",
  "高橋 直樹",
  "伊藤 陽菜",
  "渡辺 悠",
  "小林 翔太",
];
const staffOptions = (() => {
  const family = [
    "中村",
    "加藤",
    "吉田",
    "山本",
    "森",
    "鈴木",
    "石井",
    "清水",
    "木村",
    "阿部",
    "斎藤",
    "池田",
    "前田",
    "山口",
    "井上",
    "松本",
    "林",
    "岡田",
    "山崎",
  ];
  return [
    ...staff,
    ...family.flatMap((last) =>
      ["優", "彩乃", "和也", "結衣", "大輝", "葵"].map(
        (first) => last + " " + first,
      ),
    ),
  ];
})();
function staffChoices() {
  return staffOptions;
}
const { sample, sampleBatch, colors, marks, titles, latestYear, fmt, currency, ROWS, COLS } =
  (() => {
    const names = [
      "Nova Labs",
      "Orbit Systems",
      "Luma Studio",
      "Vertex AI",
      "Folio",
      "Cloudline",
      "Forma Design",
      "Aster Health",
      "Nexus Works",
      "Prism Tech",
      "Arc Finance",
      "Bloom Market",
      "Helix",
      "Terra Foods",
      "Shift Logic",
      "Vista Digital",
      "Mono Works",
      "Alto",
      "Echo Labs",
      "Axis",
    ];
    const industries = [
      "IT・通信",
      "製造",
      "デザイン",
      "IT・通信",
      "金融",
      "IT・通信",
      "建設",
      "医療",
      "製造",
      "IT・通信",
      "金融",
      "小売",
      "医療",
      "食品",
      "物流",
      "広告",
      "製造",
      "教育",
      "IT・通信",
      "物流",
    ];
    const statuses = [
      "契約中",
      "商談中",
      "契約中",
      "検討中",
      "契約中",
      "契約中",
      "商談中",
      "休止中",
      "契約中",
      "検討中",
    ];
    const colors = [
      "6359ed",
      "1887ed",
      "f47750",
      "19233d",
      "25aa83",
      "4886ec",
      "db6098",
      "0daabb",
      "8452d9",
      "e39b21",
    ];
    const marks = [
      "M6 23V9l16 14V9",
      "M6 19Q18 3 23 9T8 23Q1 21 7 14",
      "M10 6v14h12M16 7v7h7",
      "M6 8l9 14L24 8M14 8l3 5",
      "M9 23V8h13M9 15h9",
      "M6 19l6-9 5 9 6-8",
      "M7 8h16M7 15h11M7 22h5",
      "M8 15h14M15 8v14M10 10l10 10m0-10L10 20",
      "M7 22V8l15 14V8",
      "M6 21l9-14 9 14z",
    ];
    const latestYear = 2026;
    const titles = [
      "企業名",
      "業種",
      "ステータス",
      "月間売上",
      "前月比",
      "売上推移",
      "担当者",
      "更新日",
      ...Array.from(
        { length: 92 },
        (_, i) => latestYear - Math.floor(i / 12) + "年" + (12 - (i % 12)) + "月",
      ),
      "数量 (CW)",
      "単価 (CX)",
      "金額 (数式)",
      "確認済",
      "区分",
      "日付",
      "時刻",
      "日時",
      "比率",
      "メモ",
    ];
    const fmt = new Intl.NumberFormat("ja-JP");
    const currency = (n) => "¥" + fmt.format(n);
    const ROWS = 10000,
      COLS = 110;
    const monthCount = 92;
    function sampleHeader(i, months) {
      const k = i % names.length;
      let seed = i + 312;
      const rand = () =>
        (seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 4294967296;
      const amount =
        ([1284, 846, 562, 1932, 752, 1158, 429, 973, 1845, 632][i % 10] +
          ((Math.floor(i / 10) * 13) % 840)) *
        10000;
      const change = [
        12.4, 8.2, -3.6, 18.7, -5.1, 6.9, 14.3, -2.8, 9.6, 4.2, -7.5,
      ][i % 11];
      months[0] = amount;
      months[1] = Math.round(amount / (1 + change / 100));
      for (let m = 2; m < monthCount; m++)
        months[m] = Math.round(
          amount *
            (1 +
              (rand() - 0.5) * 0.33 -
              Math.sign(change) * Math.min(m, 12) * 0.029),
        );
      return [
        names[k] + (i >= 20 ? " " + (Math.floor(i / 20) + 1) : ""),
        industries[k],
        statuses[i % 10],
        amount,
        change,
        months.subarray(0, 12).reduce((a, b) => a + b),
        staff[i % 6],
        "2026-12-" + String(28 - (i % 28)).padStart(2, "0"),
      ];
    }
    function sampleTail(i) {
      return [
        (i % 12) + 1,
        "1250.50",
        "=@CW*@CX",
        i % 2 === 0,
        ["標準", "優先", "保留"][i % 3],
        "2026-12-30",
        "09:30:00",
        "2026-12-30T09:30:00",
        0.125,
        "サンプル",
      ];
    }

    function sample(i) {
      const months = new Float64Array(monthCount);
      return [...sampleHeader(i, months), ...months, ...sampleTail(i)];
    }
    function sampleBatch(start, count) {
      const months = new Float64Array(count * monthCount);
      const headers = [],
        tail = [];
      for (let i = 0; i < count; i++) {
        headers.push(
          sampleHeader(
            start + i,
            months.subarray(i * monthCount, (i + 1) * monthCount),
          ),
        );
        tail.push(sampleTail(start + i));
      }
      return { headers, months, monthCount, tail };
    }
    return {
      sample,
      sampleBatch,
      colors,
      marks,
      titles,
      latestYear,
      fmt,
      currency,
      ROWS,
      COLS,
    };
  })();
