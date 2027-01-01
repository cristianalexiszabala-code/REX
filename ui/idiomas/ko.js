/*! REX · 한국어 (설정 + 홈). 형식: [이름, 설명, 선택지, 버튼 글자, html] */
(function (root) {
const A = (root.RexAjustesIdiomas = root.RexAjustesIdiomas || {}), P = (root.RexPantallasIdiomas = root.RexPantallasIdiomas || {});
P.ko = { noche: "좋은 저녁이에요", dia: "좋은 아침이에요", tarde: "좋은 오후예요", min: "{n}분 전", h: "{n}시간 전", ayer: "어제", dias: "{n}일 전", seguir: "이어서 플레이", jugado: "{t} 플레이함", traducido: "번역 완료", traduccion: "{n}% 번역됨", cheats: "치트 {n}개 준비됨", jugar: "플레이", seguirTrad: "번역 계속하기", cheatsB: "치트", recientes: "최근 게임", sub: "게임 폴더를 열면 REX가 무엇을 할 수 있는지 알려 줘요.", abrir: "게임 열기",
  v: { biblioteca: ["라이브러리가 비어 있어요", "게임 폴더를 열면 REX가 엔진, 번역할 수 있는 것, 쓸 수 있는 치트를 찾아 줘요."], cheats: ["아직 치트가 없어요", "게임을 열면 REX가 그 엔진의 치트 팩을 불러와요."], traducciones: ["아직 번역한 게 없어요", "게임을 고르면 REX가 로컬 AI나 원하는 번역기로 번역해 줘요."], busqueda: ["찾지 못했어요", "다른 단어로 찾아보거나 철자를 확인해 보세요."], error: ["문제가 생겼어요", "파일은 안전해요. REX는 아무것도 바꾸지 않았어요. 다시 시도해 보세요."] } };
A.ko = {
  _ui: { bdAbrir: "REX 열기", bdSalir: "REX 종료", bdJugar: "{j} 플레이", bdModo: "REX 모드", bdCelular: "휴대폰 연결", titulo: "설정", buscar: "설정 검색…", restablecerSeccion: "이 섹션 초기화", nada: "그 이름의 설정을 찾지 못했어요.", porDefecto: "기본값으로 되돌리기", pulsaCambiar: "클릭해서 변경", pulsaCombinacion: "키 조합을 누르세요…", cerrar: "설정 닫기", cerrarEsc: "닫기 (Esc)", seccionRestablecida: "섹션을 초기화했어요", exportados: "설정을 내보냈어요", importados: "설정을 가져왔어요", noEsArchivo: "REX 설정 파일이 아니에요", seguro: "정말요? 한 번 더 클릭", todoRestablecido: "모두 처음 상태로 돌아갔어요", yaSeUsa: "{t}는 이미 \"{e}\"에 쓰이고 있어요", automatico: "자동", otroColor: "다른 색", version: "설정" },
  _cats: { idioma: "언어 및 지역", apariencia: "모양", fondo: "움직이는 배경", animaciones: "애니메이션", inicio: "홈 화면", botones: "버튼", rendimiento: "성능", monitor: "PC 모니터링", notif: "알림", sonido: "소리 및 음성", juegos: "게임 및 커버", traduccion: "번역", cheats: "치트 및 모드 메뉴", mascota: "마스코트", atajos: "단축키", acces: "접근성", datos: "개인정보 및 데이터", avanzado: "고급", acerca: "REX 정보" },
  "ui.acento": ["강조 색", "자동은 지금 배경의 색을 사용해요."], "ui.tema": ["패널", "배경 위 패널의 어두운 정도.", ["밝게", "어둡게", "아주 어둡게"]],
  "ui.transparencia": ["패널 투명도", "패널 너머로 배경이 보이는 정도."], "ui.desenfoque": ["유리 흐림"], "ui.esquinas": ["둥근 모서리"], "ui.texto": ["글자 크기"],
  "ui.densidad": ["밀도", "요소 사이 간격.", ["촘촘하게", "보통", "넉넉하게"]], "ui.fuente": ["글꼴", "", ["Segoe UI (Windows)", "둥근체", "고정폭", "명조체"]],
  "ui.barraTitulo": ["REX 창 막대", "최소화·최대화·닫기가 있는 REX 스타일 상단 막대."], "ui.contraste": ["고대비", "더 하얀 글자와 더 뚜렷한 테두리."],
  "fondo.id": ["배경"], "fondo.escritorio": ["Windows 바탕 화면에 놓기", "REX를 닫아도 아이콘 뒤에 보여요. 방식과 시간은 직접 골라요.", null, "선택…"], "fondo.imagen": ["내 이미지 사용", "원하는 이미지를 부드러운 시차 효과와 함께 배경으로 써요.", null, "이미지 선택…"],
  "fondo.soloEste": ["이 배경에만 적용", "켜면 아래 변경 사항이 지금 배경에만 저장돼요."], "fondo.velocidad": ["움직임 속도"], "fondo.cursor": ["커서 반응", "배경이 마우스를 따라가는 정도."],
  "fondo.deriva": ["가만히 있을 때 움직임", "카메라가 천천히 흔들려 배경이 계속 살아 있어요."], "fondo.ondaClic": ["클릭할 때 빛의 물결"], "fondo.luzCursor": ["커서 아래 빛"], "fondo.brillo": ["밝기"], "fondo.contraste": ["대비"],
  "fondo.saturacion": ["채도", "0%면 흑백이 돼요."], "fondo.tono": ["색조", "배경의 모든 색을 돌려요."], "fondo.vineta": ["비네트 (가장자리 어둡게)"], "fondo.grano": ["필름 그레인"], "fondo.fundido": ["배경 전환 시 크로스페이드"],
  "fondo.porJuego": ["게임에 맞춘 배경", "게임을 고르면 REX가 어울리는 배경을 넣어 줘요."], "fondo.oscurecer": ["메뉴 뒤를 어둡게", "아주 밝은 배경에서도 읽기 쉬워요."],
  "fondo.porPantalla": ["화면마다 다른 배경", "홈, 라이브러리, 치트, 번역마다 각자의 배경."], "fondo.desenfoqueMenus": ["메뉴를 열면 배경 흐리게"],
  "anim.activas": ["애니메이션", "끄면 모든 것이 즉시 바뀌어요."], "anim.velocidad": ["애니메이션 속도"], "anim.fisica": ["움직임 물리", "부드럽게는 더 떠다니고, 활발하게는 더 튀어요.", ["부드럽게", "보통", "활발하게"]],
  "anim.transicion": ["화면 전환", "", ["밀기", "페이드", "확대", "없음"]], "anim.entrada": ["차례로 나타나기", "요소가 하나씩 나타나요."], "anim.inclinacion": ["커버 3D 기울기"],
  "anim.reflejo": ["카드의 빛 반사"], "anim.magnetico": ["자석 버튼", "메인 버튼이 커서를 따라가는 정도."], "anim.onda": ["버튼 누를 때 물결"], "anim.chispas": ["로딩 화면의 불꽃"],
  "anim.introSalida": ["환영 화면이 사라지는 방식", "검은 화면이 가라앉거나, 녹아내리거나, 포털처럼 열리며 홈으로 이어져요.", ["가라앉기", "녹아내리기", "포털"]], "anim.intro": ["환영 인트로", "", ["전체", "짧게", "표시 안 함"]], "anim.reducir": ["움직임 줄이기", "시스템은 Windows 설정을 따라요.", ["시스템", "예", "아니요"]],
  "anim.hover": ["마우스를 올렸을 때 효과", "", ["들어 올리기", "빛나기", "커지기", "없음"]], "anim.cursorEstela": ["커서 뒤 빛의 꼬리"], "anim.confeti": ["번역이나 업적 완료 시 꽃가루"], "anim.parallax": ["화면 깊이 (시차)", "패널이 배경 위에서 커서를 따라 살짝 움직여요."],
  "ini.abrirEn": ["REX를 열면 이동할 곳", "", ["홈", "라이브러리", "마지막 게임"]], "ini.saludo": ["시간대 인사", "\"좋은 아침이에요\", \"좋은 오후예요\"…"], "ini.seguir": ["\"이어서 플레이\" 카드"], "ini.recientes": ["표시할 최근 게임 수"], "ini.consejos": ["오늘의 팁"],
  "ini.estadisticas": ["주간 요약", "플레이 시간, 번역한 줄 수, 업적."], "ini.banner": ["\"이어서 플레이\" 뒤 게임 배너"],
  "bt.estilo": ["버튼 스타일", "아래 미리보기에서 써 보세요.", ["광택", "유리", "네온", "플랫"]], "bt.borde": ["회전하는 빛 테두리", "메인 버튼에 표시."], "bt.destello": ["마우스를 올리면 반짝임"], "bt.resplandor": ["글로우"], "bt.forma": ["모양", "", ["각진", "둥근", "알약"]], "bt.vista": ["미리보기"],
  "rend.calidad": ["배경 화질", "자동은 부드럽게 유지되도록 스스로 조절해요.", ["자동", "낮음", "중간", "높음", "4K"]], "rend.fps": ["최대 FPS"], "rend.fpsSinFoco": ["REX가 뒤에 있을 때 FPS", "", ["일시정지", "15", "30", "60"]],
  "rend.modoJuego": ["게임하는 동안", "GPU를 게임에 양보해요.", ["배경 일시정지", "배경 느리게", "바꾸지 않음"]], "rend.verFps": ["FPS 카운터 표시"], "rend.aceleracion": ["메뉴 GPU 가속", "흐림과 그림자를 그래픽 카드로 처리해요."],
  "mon.activo": ["REX에서 PC 사용량 표시", "CPU, RAM, GPU, 온도."], "mon.intervalo": ["새로 고침 간격", "", ["0.5초", "1초", "2초", "5초"]], "mon.overlay": ["게임 위 미니 패널", "게임 중 구석에 FPS, CPU, GPU 표시."], "mon.posicion": ["미니 패널 위치"], "mon.alertaTemp": ["이 온도를 넘으면 경고"],
  "not.windows": ["Windows 알림", "REX가 최소화되어도 구석에 알림을 띄워요."], "not.sonido": ["알림마다 소리"], "not.noMolestar": ["게임 중 방해 금지", "알림을 모았다가 게임을 끄면 보여 줘요."], "not.duracion": ["알림 표시 시간"],
  "not.posicion": ["알림 위치", "", ["위", "오른쪽 아래", "아래 가운데"]], "not.actualizaciones": ["REX 새 버전 알림"],
  "son.activos": ["UI 소리"], "son.volumen": ["소리 크기"], "son.hover": ["마우스를 올릴 때 소리"], "voz.activa": ["REX 음성"],
  "voz.motor": ["음성 엔진", "", ["Kokoro (공식, 오프라인)", "Windows 음성", "Piper (오프라인)", "내 나라 억양 (온라인)"]], "voz.volumen": ["음성 크기"], "voz.velocidad": ["말하기 속도"],
  "voz.avisos": ["음성 알림", "번역이나 패치가 끝나면 REX가 소리 내어 알려 줘요."], "voz.pais": ["내 나라 말투로 말하기"],
  "jg.portadaAuto": ["자동 커버", "게임 로고나, 인터넷이 되면 Steam 커버를 써요."],
  "jg.forma": ["커버 모양", "", ["세로", "가로", "정사각형"]], "jg.tamano": ["커버 크기"], "jg.orden": ["라이브러리 정렬", "", ["최근 플레이", "이름", "엔진", "많이 플레이한 순"]],
  "jg.verMotor": ["커버에 엔진 표시"],
  "tr.idioma": ["번역할 언어", "", ["스페인어", "영어", "포르투갈어"]], "tr.motor": ["번역기", "", ["로컬 (오프라인)", "로컬 AI", "온라인"]], "tr.copia": ["번역 전에 백업", "원본 파일의 .bak을 항상 남겨요."], "tr.avisar": ["끝나면 알림"],
  "ch.confirmar": ["치트 적용 전에 확인"], "ch.copia": ["세이브 편집 전 .bak 만들기", "항상 추천해요."], "ch.opacidad": ["모드 메뉴 불투명도", "낮출수록 뒤의 게임이 보입니다."], "ch.tamano": ["모드 메뉴 크기"],
  "ch.posicion": ["모드 메뉴 위치", "", ["왼쪽", "가운데", "오른쪽"]], "ch.pausa": ["모드 메뉴를 열면 게임 일시정지", "RPG Maker MV와 MZ에서 적용됩니다. 비주얼 노벨은 원래 기다립니다."], "ch.favoritos": ["즐겨찾는 치트를 먼저 표시", "모드 메뉴 안에서 ★로 표시한 항목입니다."],
  "masc.reacciones": ["일어나는 일에 반응하기", "성공하면 기뻐하고, 실패하면 걱정하고, 게임 후 맞아 줍니다."],
  "masc.apartarse": ["방해하지 않기", "버튼을 가리면 비켜나거나 투명해집니다."],
  "ini.paraTi": ["「추천」 줄", "지금 게임으로 할 수 있는 일을 보여 줍니다."],
  "rend.autoBajar": ["REX가 느리면 효과 줄이기", "REX를 닫을 때까지 흐림과 그림자를 끄고 알려 줍니다."],
  "ui.modo": ["REX 모드", "배경, 애니메이션, 흐림, 마스코트를 한 번에 바꿉니다. 가벼움은 느린 PC용입니다.", ["예쁘게", "균형", "가벼움"]],
  "av.inicioOculto": ["시계 옆에 숨겨서 시작", "PC를 켤 때 창을 열지 않습니다. 필요할 때 아이콘을 클릭하세요."],
  "anim.arranque": ["REX를 열 때", "바로 들어가기는 로딩 화면, 인사, 소리를 건너뜁니다.", ["보통", "바로"]],
  "av.arranque": ["여는 데 걸리는 시간", "이 PC에서 최근 REX를 연 시간입니다."],
  "jg.ventana": ["게임 창", "게임을 열 때의 모습입니다. 게임마다 성능에서 따로 정할 수 있습니다. 플레이 중 Ctrl+Alt+Enter로 전체 화면을 켜고 끕니다.", ["그대로", "가운데", "전체 화면", "늘리기"]],
  "jg.acelerador": ["새 게임은 최대 가속", "추가한 게임은 최대 프로필로 시작합니다."],
  "dt.estadisticas": ["업적과 합계 세기", "이 PC에만 저장되며 밖으로 나가지 않습니다."],
  "fondo.horario": ["시간에 따라 배경 바꾸기", "낮에는 바다, 밤에는 은하."],
  "av.cache": ["REX 정리", "REX가 차지하는 용량을 보고 지울 것을 고르세요.", null, "보기"],
  "jg.portadaPropia": ["게임에 내 이미지 쓰기", "", null, null, "<p class=\"rxa-nota\">라이브러리에서 게임을 열고 “🖼 이미지”를 눌러 표지, 배경, 로고를 바꾸세요.</p>"],
  "jg.arteInternet": ["인터넷에서 이미지 찾기", "게임에 이미지가 없으면 REX가 Steam과 VNDB에서 찾습니다. 게임 이름만 보냅니다."],
  "masc.activa": ["마스코트 표시"], "masc.personaje": ["캐릭터", "", ["Mochi (고양이)", "Rexi", "Nubi", "Chad", "패닉", "수박"]], "masc.tamano": ["크기"], "masc.consejos": ["팁 간격"], "masc.fisica": ["끌 때 물리 효과"],
  "at.paleta": ["명령 검색"], "at.modMenu": ["게임 안에서 모드 메뉴 열기", "F7로도 항상 열 수 있습니다."], "at.fondo": ["배경만 보기"], "at.ajustes": ["설정 열기"], "at.perfil": ["프로필 바꾸기"], "at.captura": ["화면의 글자 번역"],
  "acc.daltonismo": ["색각 보조", "", ["끔", "적색약", "녹색약", "청색약", "회색조"]], "acc.cursor": ["커서 크기", "", ["보통", "크게", "아주 크게"]],
  "acc.foco": ["선택한 항목 강하게 표시", "키보드나 컨트롤러를 쓸 때 편해요."], "acc.subtitulos": ["REX가 말할 때 자막"], "acc.enlaces": ["링크에 밑줄"], "acc.tooltips": ["도움말 표시 전 대기"], "acc.mando": ["게임패드로 REX 사용", "십자키로 이동, A 확인, B 뒤로, LB/RB로 화면 전환."],
  "dt.exportar": ["설정 내보내기", "설정을 파일로 저장해 다른 PC로 옮겨요.", null, "내보내기"], "dt.importar": ["설정 가져오기", "", null, "가져오기…"], "dt.restablecer": ["모든 설정 초기화", "프로필, 게임, 번역은 지워지지 않아요.", null, "초기화…"],
 
  "av.canal": ["업데이트 채널", "", ["안정", "베타"]], "av.registro": ["오류 기록", "버그를 찾는 데 도움이 돼요. PC에만 저장돼요.", ["끔", "보통", "자세히"]], "av.carpeta": ["REX 데이터 폴더", "", null, "폴더 열기"],
  "av.desarrollador": ["개발자 모드", "도구와 기술 정보를 보여 줘요."], "av.inicioWindows": ["PC를 켜면 REX 열기"], "av.preguntarCerrar": ["REX를 닫기 전에 물어보기", "번역, 다운로드, 게임이 진행 중이면 항상 물어봐요."], "av.bandeja": ["닫으면 시계 옆에 REX 두기", "백그라운드에서 계속 실행돼요."],
  "idioma.app": ["REX 언어", "메뉴, 알림, 앱의 글자."], "idioma.preguntar": ["새 프로필마다 언어 묻기", "프로필을 만들 때 \"어떤 언어를 쓰세요?\"라고 물어요."],
  "idioma.voz": ["음성 언어", "", ["REX와 같게", "Español", "English", "Português"]], "idioma.traducirA": ["게임을 번역할 언어", "", ["REX와 같게", "Español", "English", "Português", "Français", "Deutsch"]],
  "idioma.hora": ["시간 형식", "", ["오후 3:45", "15:45"]], "idioma.fecha": ["날짜 형식"], "idioma.temperatura": ["온도"], "idioma.numeros": ["천 단위 구분 기호"],
  "ui.sombras": ["그림자", "카드와 창의 깊이."], "ui.bordes": ["패널 테두리"], "ui.iconos": ["아이콘 스타일", "", ["선", "채움", "2색"]], "ui.reloj": ["상단 막대에 시계"],
  "ui.avatar": ["아바타 모양", "", ["원", "사각형", "육각형"]], "ui.desplazamiento": ["부드러운 스크롤"], "ui.barraDesplazamiento": ["스크롤 막대", "", ["얇게", "보통", "숨김"]],
  "ac.opinar": ["의견 보내기", "REX 웹사이트를 열어 오류, 아이디어, 조언, 의견을 남겨요. 거기에 올린 글은 모두에게 공개돼요.", null, "의견 보내기"],
  "ac.version": ["버전"], "ac.actualizar": ["시작할 때 업데이트 확인"], "ac.novedades": ["이번 버전의 새 기능", "", null, "새 기능 보기"]
};
})(typeof window !== 'undefined' ? window : this);
/* Módulos de Ajustes y Colores */
(function (A) {
  const x = A.ko;
  Object.assign(x._cats, {"colores": "색상", "perfil": "프로필"});
  x._frases = {"colores": "팔레트, 주 색상과 글자", "apariencia": "글자, 패널, 아이콘과 디자인", "fondo": "뒤에 보이는 것과 움직임", "animaciones": "움직임, 등장, 효과", "botones": "모양과 빛", "inicio": "REX를 열 때 보이는 것", "juegos": "표지, 정렬, 플레이 시간", "traduccion": "언어, 서비스, 알림", "cheats": "모드 메뉴와 세이브 사본", "mascota": "함께하는 마스코트", "sonido": "효과음과 REX 목소리", "notif": "알림 시점과 위치", "rendimiento": "사용 중과 게임 중의 부드러움", "monitor": "FPS와 온도 미니 패널", "perfil": "계정, 프로필, 인트로", "idioma": "언어, 시간, 온도", "atajos": "단축키", "acces": "더 잘 보고 듣고 조작하기", "datos": "내보내기, 가져오기, 정리", "avanzado": "Windows, 트레이, 폴더", "acerca": "버전, 새 소식, 도움말"};
  Object.assign(x._ui, {"todos": "모든 모듈", "nAjustes": "설정 {n}개", "aMano": "내 마음대로", "g_ver": "모양", "g_juegos": "게임", "g_comp": "친구와 소리", "g_pc": "내 PC", "g_rex": "REX"});
  Object.assign(x, {"col.paleta": ["팔레트", "미리 맞춘 색입니다. 하나만 바꾸면 “내 마음대로”가 됩니다.", ["자동", "네온 보라", "불꽃", "바다", "숲", "분홍", "금색", "얼음", "회색", "내 마음대로"]], "col.vista": ["미리 보기", null, null, null, "<div class=\"rxa-prev\"><div><h3>제목</h3><p>앱 글자는 이렇게 보여요.</p></div><button class=\"boton\">기본</button><button class=\"boton sec\">보조</button><button class=\"switch on\" tabindex=\"-1\" aria-hidden=\"true\"></button><div class=\"barra\"><i></i></div></div>"], "col.acento2": ["보조 색상", "그라데이션의 다른 쪽 색."], "col.panel": ["패널 색상", "카드, 메뉴, 창."], "col.texto": ["글자 색상", "패널에서 읽기 어려우면 REX가 밝기를 조절해요."], "ui.acento": ["주 색상", "버튼, 메뉴, 막대. 자동은 스타일의 색을 사용해요."]});
  Object.assign(x, {"nav.modo": ["크리스마스 장식", "전구, 눈, 모자. '시즌에만'은 12월 1일부터 1월 6일까지입니다.", ["시즌에만", "항상", "끄기"]], "nav.nieve": ["떨어지는 것", "기념일에 눈, 색종이 등이 메뉴 뒤로 내립니다."], "nav.colores": ["기념일 색상", "색을 직접 고르지 않았다면 기념일 색을 씁니다."], "nav.luces": ["전구", "장식이 빛나는 방식.", ["은은하게", "고정"]], "fie.modo": ["기념일", "세계 기념일과 내 나라 기념일에 REX가 알아서 꾸며집니다. 하나를 고정할 수도 있습니다.", ["날짜에 맞춤", "없음", "크리스마스", "새해", "Velitas", "바랑키야 카니발", "20 de julio", "Amor y Amistad", "밸런타인데이", "핼러윈", "7월 4일 미국 독립기념일", "추수감사절", "카니발", "5 de julio", "Inti Raymi", "Fiestas Patrias", "25 de Mayo", "9 de Julio"]], "fie.pais": ["기념일 국가", "REX가 어느 나라의 기념일을 챙길지.", ["내 프로필 국가", "세계 기념일만", "콜롬비아", "미국", "베네수엘라", "페루", "아르헨티나"]]});
  if (x['idioma.app']) x['idioma.app'][1] = "메뉴, 알림, 앱 문구. 언어별 처음 한 번 로컬 번역기를 내려받고(키 불필요) 그 뒤로는 오프라인에서 작동해요.";
})(window.RexAjustesIdiomas);
