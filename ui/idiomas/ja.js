/*! REX · 日本語（設定 + ホーム）。形式: [ラベル, 説明, 選択肢, ボタン文字, html] */
(function (root) {
const A = (root.RexAjustesIdiomas = root.RexAjustesIdiomas || {}), P = (root.RexPantallasIdiomas = root.RexPantallasIdiomas || {});
P.ja = { noche: "こんばんは", dia: "おはようございます", tarde: "こんにちは", min: "{n}分前", h: "{n}時間前", ayer: "昨日", dias: "{n}日前", seguir: "続きをプレイ", jugado: "{t}にプレイ", traducido: "翻訳完了", traduccion: "{n}% 翻訳済み", cheats: "チート {n} 件", jugar: "プレイ", seguirTrad: "翻訳を続ける", cheatsB: "チート", recientes: "最近のゲーム", sub: "ゲームのフォルダーを開くと、REX が何ができるかを教えてくれます。", abrir: "ゲームを開く",
  v: { biblioteca: ["ライブラリは空です", "ゲームのフォルダーを開くと、REX がエンジン、翻訳できる内容、使えるチートを検出します。"], cheats: ["チートはまだありません", "ゲームを開くと、REX がそのエンジン用のチートパックを読み込みます。"], traducciones: ["まだ翻訳はありません", "ゲームを選ぶと、ローカル AI またはお好みの翻訳ツールで REX が翻訳します。"], busqueda: ["見つかりませんでした", "別の言葉で試すか、つづりを確認してください。"], error: ["問題が発生しました", "ファイルは無事です。REX は何も変更していません。もう一度お試しください。"] } };
A.ja = {
  _ui: { bdAbrir: "REXを開く", bdSalir: "REXを終了", bdJugar: "{j} をプレイ", bdModo: "REXのモード", bdCelular: "スマホとの接続", titulo: "設定", buscar: "設定を検索…", restablecerSeccion: "このセクションをリセット", nada: "その名前の設定は見つかりませんでした。", porDefecto: "初期値に戻す", pulsaCambiar: "クリックして変更", pulsaCombinacion: "キーの組み合わせを押してください…", cerrar: "設定を閉じる", cerrarEsc: "閉じる (Esc)", seccionRestablecida: "セクションをリセットしました", exportados: "設定を書き出しました", importados: "設定を読み込みました", noEsArchivo: "このファイルは REX の設定ではありません", seguro: "よろしいですか？もう一度クリック", todoRestablecido: "すべて初期状態に戻しました", yaSeUsa: "{t} はすでに「{e}」で使われています", automatico: "自動", otroColor: "ほかの色", version: "設定" },
  _cats: { idioma: "言語と地域", apariencia: "外観", fondo: "アニメーション背景", animaciones: "アニメーション", inicio: "ホーム画面", botones: "ボタン", rendimiento: "パフォーマンス", monitor: "PC モニター", notif: "通知", sonido: "サウンドと音声", juegos: "ゲームとカバー", traduccion: "翻訳", cheats: "チートと MOD メニュー", mascota: "マスコット", atajos: "ショートカット", acces: "アクセシビリティ", datos: "プライバシーとデータ", avanzado: "詳細設定", acerca: "REX について" },
  "ui.acento": ["アクセントカラー", "自動にすると、今の背景の色を使います。"], "ui.tema": ["パネル", "背景の上のパネルの暗さ。", ["明るい", "暗い", "とても暗い"]],
  "ui.transparencia": ["パネルの透明度", "パネル越しに背景がどれだけ見えるか。"], "ui.desenfoque": ["ガラスのぼかし"], "ui.esquinas": ["角の丸み"], "ui.texto": ["文字の大きさ"],
  "ui.densidad": ["密度", "要素どうしの間隔。", ["コンパクト", "標準", "ゆったり"]], "ui.fuente": ["フォント", "", ["Segoe UI (Windows)", "丸ゴシック", "等幅", "明朝"]],
  "ui.barraTitulo": ["REX のウィンドウバー", "最小化・最大化・閉じるが付いた REX スタイルの上部バー。"], "ui.contraste": ["ハイコントラスト", "文字をより白く、枠線をはっきりさせます。"],
  "fondo.id": ["背景"], "fondo.escritorio": ["Windowsのデスクトップに表示", "REXを閉じてもアイコンの後ろで動きます。表示方法と時間は自分で選べます。", null, "選ぶ…"], "fondo.imagen": ["自分の画像を使う", "好きな画像をやわらかな視差つきで背景にします。", null, "画像を選ぶ…"],
  "fondo.soloEste": ["この背景だけの設定", "オンにすると、下の変更は今の背景にだけ保存されます。"], "fondo.velocidad": ["動きの速さ"], "fondo.cursor": ["カーソルへの反応", "背景がマウスをどれだけ追うか。"],
  "fondo.deriva": ["放置中の動き", "カメラがゆっくり揺れて背景が止まりません。"], "fondo.ondaClic": ["クリック時の光の波"], "fondo.luzCursor": ["カーソルの下の光"], "fondo.brillo": ["明るさ"], "fondo.contraste": ["コントラスト"],
  "fondo.saturacion": ["彩度", "0% で白黒になります。"], "fondo.tono": ["色相", "背景の色をすべて回転させます。"], "fondo.vineta": ["ビネット（周辺を暗く）"], "fondo.grano": ["フィルムグレイン"], "fondo.fundido": ["背景切り替え時のクロスフェード"],
  "fondo.porJuego": ["ゲームに合わせた背景", "ゲームを選ぶと、REX が合う背景にします。"], "fondo.oscurecer": ["メニューの後ろを暗くする", "明るい背景でも読みやすくなります。"],
  "fondo.porPantalla": ["画面ごとに別の背景", "ホーム、ライブラリ、チート、翻訳にそれぞれの背景。"], "fondo.desenfoqueMenus": ["メニューを開いたら背景をぼかす"],
  "anim.activas": ["アニメーション", "オフにするとすべて瞬時に切り替わります。"], "anim.velocidad": ["アニメーションの速さ"], "anim.fisica": ["動きの物理", "ソフトはふわっと、ライブリーはよく弾みます。", ["ソフト", "標準", "ライブリー"]],
  "anim.transicion": ["画面の切り替え", "", ["スライド", "フェード", "ズーム", "なし"]], "anim.entrada": ["順番に表示", "要素が一つずつ現れます。"], "anim.inclinacion": ["カバーの 3D 傾き"],
  "anim.reflejo": ["カードの光の反射"], "anim.magnetico": ["マグネットボタン", "メインボタンがカーソルを追う強さ。"], "anim.onda": ["ボタンを押したときの波紋"], "anim.chispas": ["読み込み画面の火花"],
  "anim.introSalida": ["ようこその消え方", "黒い画面が沈む・溶ける・ポータルのように開いてホームへ。", ["沈む", "溶ける", "ポータル"]], "anim.intro": ["ようこそイントロ", "", ["フル", "短め", "表示しない"]], "anim.reducir": ["動きを減らす", "システムは Windows の設定に従います。", ["システム", "はい", "いいえ"]],
  "anim.hover": ["ホバー効果", "", ["浮かせる", "光らせる", "拡大", "なし"]], "anim.cursorEstela": ["カーソルの光の軌跡"], "anim.confeti": ["翻訳や実績の完了時に紙吹雪"], "anim.parallax": ["画面の奥行き（視差）", "パネルが背景の上でカーソルに合わせて少し動きます。"],
  "ini.abrirEn": ["REX を開いたときの画面", "", ["ホーム", "ライブラリ", "最後のゲーム"]], "ini.saludo": ["時間帯のあいさつ", "「おはようございます」「こんにちは」など"], "ini.seguir": ["「続きをプレイ」カード"], "ini.recientes": ["表示する最近のゲーム数"], "ini.consejos": ["今日のヒント"],
  "ini.estadisticas": ["週間まとめ", "プレイ時間、翻訳した行数、実績。"], "ini.banner": ["「続きをプレイ」の後ろにゲームのバナー"],
  "bt.estilo": ["ボタンのスタイル", "下のプレビューで試せます。", ["シャイン", "ガラス", "ネオン", "フラット"]], "bt.borde": ["回転する光の枠", "メインボタンに表示。"], "bt.destello": ["ホバー時のきらめき"], "bt.resplandor": ["グロー"], "bt.forma": ["形", "", ["角", "丸み", "ピル"]], "bt.vista": ["プレビュー"],
  "rend.calidad": ["背景の画質", "自動はなめらかさを保つよう調整します。", ["自動", "低", "中", "高", "4K"]], "rend.fps": ["最大 FPS"], "rend.fpsSinFoco": ["REX がバックグラウンドのときの FPS", "", ["一時停止", "15", "30", "60"]],
  "rend.modoJuego": ["プレイ中", "GPU をゲームに空けます。", ["背景を一時停止", "背景を低速に", "変更しない"]], "rend.verFps": ["FPS カウンターを表示"], "rend.aceleracion": ["メニューの GPU アクセラレーション", "ぼかしや影をグラフィックカードで処理します。"],
  "mon.activo": ["REX で PC の使用状況を表示", "CPU、RAM、GPU、温度。"], "mon.intervalo": ["更新間隔", "", ["0.5 秒", "1 秒", "2 秒", "5 秒"]], "mon.overlay": ["ゲーム上のミニパネル", "プレイ中、隅に FPS・CPU・GPU を表示。"], "mon.posicion": ["ミニパネルの位置"], "mon.alertaTemp": ["この温度を超えたら警告"],
  "not.windows": ["Windows の通知", "REX が最小化されていても隅に通知します。"], "not.sonido": ["通知ごとにサウンド"], "not.noMolestar": ["プレイ中は通知しない", "通知をためて、ゲーム終了後に表示します。"], "not.duracion": ["通知の表示時間"],
  "not.posicion": ["通知の表示位置", "", ["上", "右下", "下中央"]], "not.actualizaciones": ["REX の新しいバージョンを知らせる"],
  "son.activos": ["UI サウンド"], "son.volumen": ["サウンドの音量"], "son.hover": ["ホバー時のサウンド"], "voz.activa": ["REX の音声"],
  "voz.motor": ["音声エンジン", "", ["Kokoro（公式・オフライン）", "Windows の音声", "Piper（オフライン）", "あなたの国のなまり（オンライン）"]], "voz.volumen": ["音声の音量"], "voz.velocidad": ["話す速さ"],
  "voz.avisos": ["音声での通知", "翻訳やパッチが終わると REX が声で知らせます。"], "voz.pais": ["自分の国の話し方にする"],
  "jg.portadaAuto": ["自動カバー", "ゲームのロゴ、またはネット接続時は Steam のカバーを使います。"],
  "jg.forma": ["カバーの形", "", ["縦長", "横長", "正方形"]], "jg.tamano": ["カバーの大きさ"], "jg.orden": ["ライブラリの並び順", "", ["最近プレイ", "名前", "エンジン", "プレイ時間順"]],
  "jg.verMotor": ["カバーにエンジンを表示"],
  "tr.idioma": ["翻訳先", "", ["スペイン語", "英語", "ポルトガル語"]], "tr.motor": ["翻訳エンジン", "", ["ローカル（オフライン）", "ローカル AI", "オンライン"]], "tr.copia": ["翻訳前にバックアップ", "元のファイルの .bak を必ず残します。"], "tr.avisar": ["終わったら知らせる"],
  "ch.confirmar": ["チートを適用する前に確認"], "ch.copia": ["セーブ編集前に .bak を作成", "常におすすめです。"], "ch.opacidad": ["MOD メニューの不透明度", "低くすると後ろのゲームが見えます。"], "ch.tamano": ["MOD メニューの大きさ"],
  "ch.posicion": ["MOD メニューの位置", "", ["左", "中央", "右"]], "ch.pausa": ["MOD メニューを開いたらゲームを一時停止", "RPG ツクール MV と MZ で有効です。ビジュアルノベルは自動で待ちます。"], "ch.favoritos": ["お気に入りのチートを先に表示", "MOD メニュー内で ★ を付けたものです。"],
  "masc.reacciones": ["出来事に反応する", "成功を喜び、失敗を心配し、ゲーム後に迎えてくれます。"],
  "masc.apartarse": ["じゃまをしない", "ボタンに重なると移動するか半透明になります。"],
  "ini.paraTi": ["「おすすめ」の列", "ゲームで今できることを表示します。"],
  "rend.autoBajar": ["REXが遅いとき効果を減らす", "REXを閉じるまで、ぼかしと影を消してお知らせします。"],
  "ui.modo": ["REXのモード", "背景、アニメーション、ぼかし、マスコットを一度に変更します。「軽量」は遅いPC向けです。", ["きれい", "バランス", "軽量"]],
  "av.inicioOculto": ["時計の横に隠れて起動", "PC起動時にウィンドウを開きません。必要なときにアイコンをクリックします。"],
  "anim.arranque": ["REX を開くとき", "「直接」は読み込み画面・あいさつ・音を省きます。", ["通常", "直接"]],
  "av.arranque": ["起動にかかる時間", "この PC での最近の起動時間です。"],
  "jg.ventana": ["ゲームのウィンドウ", "開いたときの表示方法です。ゲームごとに「パフォーマンス」で変えられます。プレイ中は Ctrl+Alt+Enter で全画面を切り替えます。", ["そのまま", "中央", "全画面", "引き伸ばし"]],
  "jg.acelerador": ["新しいゲームは最大ブースト", "追加したゲームは「最大」プロファイルで始まります。"],
  "dt.estadisticas": ["実績と合計を数える", "この PC の中だけ。外部には送られません。"],
  "fondo.horario": ["時間帯で背景を変える", "昼は海、夜は銀河。"],
  "av.cache": ["REX の掃除", "REX の使用容量を見て、消すものを選べます。", null, "見る"],
  "jg.portadaPropia": ["ゲームに自分の画像を使う", "", null, null, "<p class=\"rxa-nota\">ライブラリでゲームを開き、「🖼 画像」を押すとカバー・背景・ロゴを変更できます。</p>"],
  "jg.arteInternet": ["インターネットで画像を探す", "ゲームに画像がない場合、REX が Steam と VNDB で探します。送るのはゲーム名だけです。"],
  "masc.activa": ["マスコットを表示"], "masc.personaje": ["キャラクター", "", ["Mochi（ネコ）", "Rexi", "Nubi", "Chad", "パニック", "スイカ"]], "masc.tamano": ["大きさ"], "masc.consejos": ["ヒントの間隔"], "masc.fisica": ["ドラッグ時の物理"],
  "at.paleta": ["コマンドを検索"], "at.modMenu": ["ゲーム内で MOD メニューを開く", "F7 でもいつでも開けます。"], "at.fondo": ["背景だけを表示"], "at.ajustes": ["設定を開く"], "at.perfil": ["プロフィールを切り替え"], "at.captura": ["画面の文字を翻訳"],
  "acc.daltonismo": ["色覚サポート", "", ["オフ", "1 型（赤）", "2 型（緑）", "3 型（青）", "グレースケール"]], "acc.cursor": ["カーソルの大きさ", "", ["標準", "大", "特大"]],
  "acc.foco": ["選択中の項目を強調", "キーボードやコントローラーで便利です。"], "acc.subtitulos": ["REX が話すときに字幕"], "acc.enlaces": ["リンクに下線"], "acc.tooltips": ["ヒント表示までの待ち時間"], "acc.mando": ["ゲームパッドでREXを使う", "十字キーで移動、Aで決定、Bで戻る、LB/RBで画面切替。"],
  "dt.exportar": ["設定を書き出す", "設定をファイルに保存して別の PC に移せます。", null, "書き出す"], "dt.importar": ["設定を読み込む", "", null, "読み込む…"], "dt.restablecer": ["すべての設定をリセット", "プロフィール、ゲーム、翻訳は消えません。", null, "リセット…"],
 
  "av.canal": ["アップデートチャンネル", "", ["安定版", "ベータ"]], "av.registro": ["エラーログ", "不具合の調査に役立ちます。PC 内にだけ保存。", ["オフ", "標準", "詳細"]], "av.carpeta": ["REX のデータフォルダー", "", null, "フォルダーを開く"],
  "av.desarrollador": ["開発者モード", "ツールと技術的な情報を表示します。"], "av.inicioWindows": ["PC 起動時に REX を開く"], "av.preguntarCerrar": ["REX を閉じる前に確認する", "翻訳・ダウンロード・ゲームの実行中は必ず確認します。"], "av.bandeja": ["閉じたら時計の横に REX を残す", "バックグラウンドで動き続けます。"],
  "idioma.app": ["REX の言語", "メニュー、通知、アプリの文章。"], "idioma.preguntar": ["新しいプロフィールごとに言語を聞く", "プロフィール作成時に「何語を話しますか？」と聞きます。"],
  "idioma.voz": ["音声の言語", "", ["REX と同じ", "Español", "English", "Português"]], "idioma.traducirA": ["ゲームの翻訳先の言語", "", ["REX と同じ", "Español", "English", "Português", "Français", "Deutsch"]],
  "idioma.hora": ["時刻の形式", "", ["午後 3:45", "15:45"]], "idioma.fecha": ["日付の形式"], "idioma.temperatura": ["温度"], "idioma.numeros": ["桁区切り"],
  "ui.sombras": ["影", "カードやウィンドウの奥行き。"], "ui.bordes": ["パネルの枠線"], "ui.iconos": ["アイコンのスタイル", "", ["線", "塗り", "2 色"]], "ui.reloj": ["上部バーに時計"],
  "ui.avatar": ["アバターの形", "", ["円", "四角", "六角形"]], "ui.desplazamiento": ["なめらかスクロール"], "ui.barraDesplazamiento": ["スクロールバー", "", ["細い", "標準", "非表示"]],
  "ac.opinar": ["感想を聞かせて", "REXのサイトを開き、不具合やアイデア、アドバイス、感想を投稿できます。投稿内容は公開されます。", null, "感想を送る"],
  "ac.version": ["バージョン"], "ac.actualizar": ["起動時にアップデートを確認"], "ac.novedades": ["このバージョンの新機能", "", null, "新機能を見る"]
};
})(typeof window !== 'undefined' ? window : this);
/* Módulos de Ajustes y Colores */
(function (A) {
  const x = A.ja;
  Object.assign(x._cats, {"colores": "色", "perfil": "プロフィール"});
  x._frases = {"colores": "配色、メインカラー、文字", "apariencia": "文字、パネル、アイコン、デザイン", "fondo": "背景の見た目と動き", "animaciones": "動き、登場、エフェクト", "botones": "ボタンの形と光", "inicio": "起動時に表示するもの", "juegos": "カバー、並び順、プレイ時間", "traduccion": "言語、サービス、通知", "cheats": "MODメニューとセーブの控え", "mascota": "相棒の選択と動き", "sonido": "効果音とREXの声", "notif": "通知のタイミングと位置", "rendimiento": "操作中とプレイ中の軽さ", "monitor": "FPSと温度のミニパネル", "perfil": "アカウント、プロフィール、イントロ", "idioma": "言語、時刻、温度", "atajos": "ショートカットキー", "acces": "見やすく、聞きやすく、操作しやすく", "datos": "書き出し、読み込み、掃除", "avanzado": "Windows、通知領域、フォルダー", "acerca": "バージョン、新機能、ヘルプ"};
  Object.assign(x._ui, {"todos": "すべてのモジュール", "nAjustes": "設定 {n} 件", "aMano": "自分好み", "g_ver": "見た目", "g_juegos": "ゲーム", "g_comp": "相棒とサウンド", "g_pc": "あなたのPC", "g_rex": "REX"});
  Object.assign(x, {"col.paleta": ["配色", "組み合わせ済みの色です。1つだけ変えると「自分好み」になります。", ["自動", "ネオンバイオレット", "炎", "海", "森", "ピンク", "金", "氷", "グレー", "自分好み"]], "col.vista": ["プレビュー", null, null, null, "<div class=\"rxa-prev\"><div><h3>タイトル</h3><p>アプリの文字はこう見えます。</p></div><button class=\"boton\">メイン</button><button class=\"boton sec\">サブ</button><button class=\"switch on\" tabindex=\"-1\" aria-hidden=\"true\"></button><div class=\"barra\"><i></i></div></div>"], "col.acento2": ["サブカラー", "グラデーションのもう一方の色。"], "col.panel": ["パネルの色", "カード、メニュー、ウィンドウ。"], "col.texto": ["文字の色", "パネル上で読みにくい場合、REXが明るさを調整します。"], "ui.acento": ["メインカラー", "ボタン、メニュー、バーの色。自動はスタイルの色を使います。"]});
  Object.assign(x, {"nav.modo": ["クリスマスの飾り", "ライト、雪、帽子。「季節だけ」は12月1日から1月6日まで。", ["季節だけ", "いつも", "なし"]], "nav.nieve": ["降ってくるもの", "お祭りの日に雪や紙吹雪がメニューの後ろに舞います。"], "nav.colores": ["お祭りの色", "自分の色を選んでいなければ、お祭りの色になります。"], "nav.luces": ["イルミネーション", "飾りの光り方。", ["ゆっくり点滅", "点灯のまま"]], "fie.modo": ["お祭り", "世界と自分の国の祝日に、REXが自動で飾り付けます。ひとつを固定することもできます。", ["日付に合わせる", "なし", "クリスマス", "お正月", "Velitas", "バランキージャのカーニバル", "20 de julio", "Amor y Amistad", "バレンタインデー", "ハロウィン", "7月4日（アメリカ独立記念日）", "感謝祭", "カーニバル", "5 de julio", "Inti Raymi", "Fiestas Patrias", "25 de Mayo", "9 de Julio"]], "fie.pais": ["お祭りの国", "REXが祝うお祭りの国。", ["プロフィールの国", "世界共通のみ", "コロンビア", "アメリカ", "ベネズエラ", "ペルー", "アルゼンチン"]]});
  if (x['idioma.app']) x['idioma.app'][1] = "メニュー、通知、アプリの文章。各言語の初回はローカル翻訳機をダウンロードします（キー不要）。その後はオフラインで使えます。";
})(window.RexAjustesIdiomas);
