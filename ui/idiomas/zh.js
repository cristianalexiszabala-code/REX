/*! REX · 简体中文（设置 + 主页）。格式：[名称, 说明, 选项, 按钮文字, html] */
(function (root) {
const A = (root.RexAjustesIdiomas = root.RexAjustesIdiomas || {}), P = (root.RexPantallasIdiomas = root.RexPantallasIdiomas || {});
P.zh = { noche: "晚上好", dia: "早上好", tarde: "下午好", min: "{n} 分钟前", h: "{n} 小时前", ayer: "昨天", dias: "{n} 天前", seguir: "继续游戏", jugado: "{t}玩过", traducido: "已全部翻译", traduccion: "已翻译 {n}%", cheats: "{n} 个作弊可用", jugar: "开始游戏", seguirTrad: "继续翻译", cheatsB: "作弊", recientes: "最近游玩", sub: "打开一个游戏文件夹，REX 会告诉你能做什么。", abrir: "打开游戏",
  v: { biblioteca: ["你的游戏库是空的", "打开一个游戏文件夹，REX 会识别引擎、可翻译的内容和可用的作弊。"], cheats: ["还没有作弊", "打开游戏后，REX 会加载该引擎的作弊包。"], traducciones: ["还没有翻译", "选择一个游戏，REX 会用本地 AI 或你喜欢的翻译器来翻译。"], busqueda: ["没有找到", "换个词试试，或检查一下拼写。"], error: ["出了点问题", "你的文件没事：REX 什么都没改。可以再试一次。"] } };
A.zh = {
  _ui: { bdAbrir: "打开 REX", bdSalir: "退出 REX", bdJugar: "玩 {j}", bdModo: "REX 模式", bdCelular: "手机连接", titulo: "设置", buscar: "搜索设置…", restablecerSeccion: "重置本节", nada: "没有找到这个名字的设置。", porDefecto: "恢复默认", pulsaCambiar: "点击修改", pulsaCombinacion: "请按下组合键…", cerrar: "关闭设置", cerrarEsc: "关闭 (Esc)", seccionRestablecida: "本节已重置", exportados: "设置已导出", importados: "设置已导入", noEsArchivo: "这不是 REX 的设置文件", seguro: "确定吗？再点一次", todoRestablecido: "全部已恢复默认", yaSeUsa: "{t} 已被“{e}”使用", automatico: "自动", otroColor: "其他颜色", version: "设置" },
  _cats: { idioma: "语言和地区", apariencia: "外观", fondo: "动态背景", animaciones: "动画", inicio: "主页", botones: "按钮", rendimiento: "性能", monitor: "电脑监控", notif: "通知", sonido: "声音和语音", juegos: "游戏和封面", traduccion: "翻译", cheats: "作弊和模组菜单", mascota: "吉祥物", atajos: "快捷键", acces: "辅助功能", datos: "隐私和数据", avanzado: "高级", acerca: "关于 REX" },
  "ui.acento": ["强调色", "自动会使用当前背景的颜色。"], "ui.tema": ["面板", "面板在背景上的深浅。", ["浅色", "深色", "很深"]],
  "ui.transparencia": ["面板透明度", "透过面板能看到多少背景。"], "ui.desenfoque": ["玻璃模糊"], "ui.esquinas": ["圆角"], "ui.texto": ["文字大小"],
  "ui.densidad": ["密度", "元素之间的间距。", ["紧凑", "标准", "宽松"]], "ui.fuente": ["字体", "", ["Segoe UI (Windows)", "圆体", "等宽", "衬线"]],
  "ui.barraTitulo": ["REX 窗口栏", "带最小化、最大化和关闭的 REX 风格顶栏。"], "ui.contraste": ["高对比度", "文字更白，边框更清晰。"],
  "fondo.id": ["背景"], "fondo.escritorio": ["放到 Windows 桌面", "显示在图标后面，关闭 REX 也可以。方式和时间由你选择。", null, "选择方式…"], "fondo.imagen": ["使用我的图片", "把你自己的图片设为背景，带柔和视差。", null, "选择图片…"],
  "fondo.soloEste": ["仅对此背景生效", "开启后，下面的修改只保存到当前背景。"], "fondo.velocidad": ["运动速度"], "fondo.cursor": ["跟随鼠标", "背景跟随鼠标的程度。"],
  "fondo.deriva": ["空闲时的运动", "镜头会缓缓摆动，让背景保持生动。"], "fondo.ondaClic": ["点击时的光波"], "fondo.luzCursor": ["鼠标下的光"], "fondo.brillo": ["亮度"], "fondo.contraste": ["对比度"],
  "fondo.saturacion": ["饱和度", "0% 会变成黑白。"], "fondo.tono": ["色调", "旋转背景的所有颜色。"], "fondo.vineta": ["暗角"], "fondo.grano": ["胶片颗粒"], "fondo.fundido": ["切换背景时的淡入淡出"],
  "fondo.porJuego": ["根据游戏换背景", "选择游戏时，REX 会换上相配的背景。"], "fondo.oscurecer": ["菜单后方变暗", "在很亮的背景上更容易阅读。"],
  "fondo.porPantalla": ["每个页面用不同背景", "主页、游戏库、作弊和翻译各有背景。"], "fondo.desenfoqueMenus": ["打开菜单时模糊背景"],
  "anim.activas": ["动画", "关闭后所有变化都会立即完成。"], "anim.velocidad": ["动画速度"], "anim.fisica": ["运动物理", "柔和更飘逸；活泼更有弹性。", ["柔和", "标准", "活泼"]],
  "anim.transicion": ["页面切换", "", ["滑动", "淡化", "缩放", "无"]], "anim.entrada": ["依次出现", "元素一个接一个出现。"], "anim.inclinacion": ["封面 3D 倾斜"],
  "anim.reflejo": ["卡片上的光泽"], "anim.magnetico": ["磁吸按钮", "主按钮跟随鼠标的程度。"], "anim.onda": ["点击按钮时的波纹"], "anim.chispas": ["加载画面的火花"],
  "anim.introSalida": ["欢迎画面的退出方式", "黑色画面下沉、溶解，或像传送门一样打开进入主页。", ["下沉", "溶解", "传送门"]], "anim.intro": ["欢迎动画", "", ["完整", "简短", "不显示"]], "anim.reducir": ["减少动态效果", "系统会跟随 Windows 的设置。", ["系统", "是", "否"]],
  "anim.hover": ["悬停效果", "", ["上浮", "发光", "放大", "无"]], "anim.cursorEstela": ["鼠标后的光迹"], "anim.confeti": ["完成翻译或成就时撒彩纸"], "anim.parallax": ["界面景深（视差）", "面板会随鼠标在背景上轻微移动。"],
  "ini.abrirEn": ["打开 REX 时进入", "", ["主页", "游戏库", "上次的游戏"]], "ini.saludo": ["按时间问候", "“早上好”“下午好”…"], "ini.seguir": ["“继续游戏”卡片"], "ini.recientes": ["显示的最近游戏数"], "ini.consejos": ["每日提示"],
  "ini.estadisticas": ["本周总结", "游戏时长、翻译行数和成就。"], "ini.banner": ["“继续游戏”后面的游戏横幅"],
  "bt.estilo": ["按钮风格", "在下面的预览中试试。", ["光泽", "玻璃", "霓虹", "扁平"]], "bt.borde": ["旋转光边", "用于主按钮。"], "bt.destello": ["悬停时闪光"], "bt.resplandor": ["光晕"], "bt.forma": ["形状", "", ["直角", "圆角", "胶囊"]], "bt.vista": ["预览"],
  "rend.calidad": ["背景画质", "自动会自行调整以保持流畅。", ["自动", "低", "中", "高", "4K"]], "rend.fps": ["最高 FPS"], "rend.fpsSinFoco": ["REX 在后台时的 FPS", "", ["暂停", "15", "30", "60"]],
  "rend.modoJuego": ["玩游戏时", "把 GPU 留给游戏。", ["暂停背景", "背景减速", "不改变"]], "rend.verFps": ["显示 FPS 计数"], "rend.aceleracion": ["菜单 GPU 加速", "用显卡处理模糊和阴影。"],
  "mon.activo": ["在 REX 中显示电脑占用", "CPU、内存、GPU 和温度。"], "mon.intervalo": ["刷新间隔", "", ["0.5 秒", "1 秒", "2 秒", "5 秒"]], "mon.overlay": ["游戏上的迷你面板", "游戏时在角落显示 FPS、CPU 和 GPU。"], "mon.posicion": ["迷你面板位置"], "mon.alertaTemp": ["温度超过此值时提醒"],
  "not.windows": ["Windows 通知", "即使 REX 最小化，也会在角落提醒。"], "not.sonido": ["每条通知播放声音"], "not.noMolestar": ["游戏时勿扰", "先保存通知，关闭游戏后再显示。"], "not.duracion": ["通知显示时长"],
  "not.posicion": ["通知位置", "", ["顶部", "右下角", "底部居中"]], "not.actualizaciones": ["提醒 REX 新版本"],
  "son.activos": ["界面音效"], "son.volumen": ["音效音量"], "son.hover": ["悬停音效"], "voz.activa": ["REX 语音"],
  "voz.motor": ["语音引擎", "", ["Kokoro（官方，离线）", "Windows 语音", "Piper（离线）", "你所在国家的口音（在线）"]], "voz.volumen": ["语音音量"], "voz.velocidad": ["语速"],
  "voz.avisos": ["语音提醒", "翻译或补丁完成时，REX 会大声告诉你。"], "voz.pais": ["用我国家的说法说话"],
  "jg.portadaAuto": ["自动封面", "使用游戏标志，联网时使用 Steam 封面。"],
  "jg.forma": ["封面形状", "", ["竖版", "横版", "方形"]], "jg.tamano": ["封面大小"], "jg.orden": ["游戏库排序", "", ["最近游玩", "名称", "引擎", "游玩时间最长"]],
  "jg.verMotor": ["在封面上显示引擎"],
  "tr.idioma": ["翻译成", "", ["西班牙语", "英语", "葡萄牙语"]], "tr.motor": ["翻译器", "", ["本地离线", "本地 AI", "在线"]], "tr.copia": ["翻译前备份", "始终保留原始文件的 .bak。"], "tr.avisar": ["完成时提醒"],
  "ch.confirmar": ["应用作弊前确认"], "ch.copia": ["编辑存档前创建 .bak", "始终推荐。"], "ch.opacidad": ["模组菜单不透明度", "数值越低，越能看到后面的游戏。"], "ch.tamano": ["模组菜单大小"],
  "ch.posicion": ["模组菜单位置", "", ["左", "中", "右"]], "ch.pausa": ["打开模组菜单时暂停游戏", "适用于 RPG Maker MV 和 MZ。视觉小说本来就会等待。"], "ch.favoritos": ["优先显示我收藏的作弊", "你在模组菜单中用 ★ 标记的项目。"],
  "masc.reacciones": ["对发生的事作出反应", "成功时庆祝，出错时担心，游戏结束后迎接你。"],
  "masc.apartarse": ["不挡路", "挡住按钮时会走开或变透明。"],
  "ini.paraTi": ["「为你推荐」栏", "现在可以用你的游戏做什么。"],
  "rend.autoBajar": ["REX 变慢时降低特效", "在关闭 REX 前去掉模糊和阴影，并通知你。"],
  "ui.modo": ["REX 模式", "一键更改背景、动画、模糊和宠物。轻量适合较慢的电脑。", ["精美", "均衡", "轻量"]],
  "av.inicioOculto": ["启动时隐藏在时钟旁", "开机时 REX 不打开窗口，需要时点击图标即可。"],
  "anim.arranque": ["打开 REX 时", "“直接”会跳过加载画面、问候和声音。", ["正常", "直接"]],
  "av.arranque": ["打开所需时间", "最近几次在这台电脑上打开 REX 的时间。"],
  "jg.ventana": ["游戏窗口", "打开游戏时的显示方式。每个游戏可在“性能”中单独设置。游戏中按 Ctrl+Alt+Enter 开关全屏。", ["保持原样", "居中", "全屏", "拉伸"]],
  "jg.acelerador": ["新游戏使用最大加速", "新添加的游戏从“最大”配置开始。"],
  "dt.estadisticas": ["统计成就和总数", "仅保存在这台电脑上，不会外传。"],
  "fondo.horario": ["按时间更换背景", "白天是海洋，夜晚是银河。"],
  "av.cache": ["REX 清理", "查看 REX 占用的空间并选择要删除的内容。", null, "查看"],
  "jg.portadaPropia": ["为游戏使用自己的图片", "", null, null, "<p class=\"rxa-nota\">在游戏库中打开游戏，点击“🖼 图片”即可更换封面、背景和徽标。</p>"],
  "jg.arteInternet": ["在网上查找图片", "如果游戏没有自带图片，REX 会在 Steam 和 VNDB 上查找。只发送游戏名称。"],
  "masc.activa": ["显示吉祥物"], "masc.personaje": ["角色", "", ["Mochi（猫）", "Rexi", "Nubi", "Chad", "惊慌", "西瓜"]], "masc.tamano": ["大小"], "masc.consejos": ["提示间隔"], "masc.fisica": ["拖动时的物理效果"],
  "at.paleta": ["搜索命令"], "at.modMenu": ["在游戏中打开模组菜单", "F7 也始终可以打开。"], "at.fondo": ["仅显示背景"], "at.ajustes": ["打开设置"], "at.perfil": ["切换档案"], "at.captura": ["翻译屏幕上的文字"],
  "acc.daltonismo": ["色盲辅助", "", ["关闭", "红色盲", "绿色盲", "蓝色盲", "灰度"]], "acc.cursor": ["鼠标指针大小", "", ["标准", "大", "特大"]],
  "acc.foco": ["突出显示选中项", "使用键盘或手柄时很有用。"], "acc.subtitulos": ["REX 说话时显示字幕"], "acc.enlaces": ["链接加下划线"], "acc.tooltips": ["提示出现前的等待"], "acc.mando": ["用手柄操作 REX", "方向键移动，A 确认，B 返回，LB/RB 切换页面。"],
  "dt.exportar": ["导出设置", "把设置保存为文件，带到另一台电脑。", null, "导出"], "dt.importar": ["导入设置", "", null, "导入…"], "dt.restablecer": ["重置全部设置", "不会删除你的档案、游戏和翻译。", null, "重置…"],
 
  "av.canal": ["更新渠道", "", ["稳定版", "测试版"]], "av.registro": ["错误日志", "帮助查找问题，只保存在你的电脑上。", ["关闭", "标准", "详细"]], "av.carpeta": ["REX 数据文件夹", "", null, "打开文件夹"],
  "av.desarrollador": ["开发者模式", "显示工具和技术细节。"], "av.inicioWindows": ["开机时打开 REX"], "av.preguntarCerrar": ["关闭 REX 前先询问", "有翻译、下载或游戏正在进行时,一定会询问。"], "av.bandeja": ["关闭时把 REX 留在时钟旁", "继续在后台运行。"],
  "idioma.app": ["REX 语言", "菜单、提醒和应用文字。"], "idioma.preguntar": ["为每个新档案询问语言", "创建档案时，REX 会问“你说什么语言？”。"],
  "idioma.voz": ["语音语言", "", ["与 REX 相同", "Español", "English", "Português"]], "idioma.traducirA": ["把游戏翻译成的语言", "", ["与 REX 相同", "Español", "English", "Português", "Français", "Deutsch"]],
  "idioma.hora": ["时间格式", "", ["下午 3:45", "15:45"]], "idioma.fecha": ["日期格式"], "idioma.temperatura": ["温度"], "idioma.numeros": ["千位分隔符"],
  "ui.sombras": ["阴影", "卡片和窗口的立体感。"], "ui.bordes": ["面板边框"], "ui.iconos": ["图标风格", "", ["线条", "填充", "双色"]], "ui.reloj": ["顶栏显示时钟"],
  "ui.avatar": ["头像形状", "", ["圆形", "方形", "六边形"]], "ui.desplazamiento": ["平滑滚动"], "ui.barraDesplazamiento": ["滚动条", "", ["细", "标准", "隐藏"]],
  "ac.opinar": ["说说你的看法", "打开REX网站，分享问题、想法、建议或评价。你在那里发布的内容是公开的。", null, "发表意见"],
  "ac.version": ["版本"], "ac.actualizar": ["启动时检查更新"], "ac.novedades": ["本版本新内容", "", null, "查看新内容"]
};
})(typeof window !== 'undefined' ? window : this);
/* Módulos de Ajustes y Colores */
(function (A) {
  const x = A.zh;
  Object.assign(x._cats, {"colores": "颜色", "perfil": "个人资料"});
  x._frases = {"colores": "配色、主色和文字", "apariencia": "文字、面板、图标和布局", "fondo": "背景画面及其动态", "animaciones": "动作、入场和特效", "botones": "样式、形状和光效", "inicio": "打开 REX 时显示的内容", "juegos": "封面、排序和游玩时间", "traduccion": "语言、服务和提示", "cheats": "模组菜单和存档副本", "mascota": "陪伴你的吉祥物", "sonido": "音效和 REX 语音", "notif": "提示何时出现在哪里", "rendimiento": "使用和游戏时的流畅度", "monitor": "显示 FPS 和温度的小面板", "perfil": "账户、档案和开场", "idioma": "语言、时间和温度", "atajos": "快捷键", "acces": "看得清、听得见、好操作", "datos": "导出、导入和清理", "avanzado": "Windows、托盘和文件夹", "acerca": "版本、新内容和帮助"};
  Object.assign(x._ui, {"todos": "全部模块", "nAjustes": "{n} 项设置", "aMano": "自定义", "g_ver": "外观", "g_juegos": "游戏", "g_comp": "伙伴与声音", "g_pc": "你的电脑", "g_rex": "REX"});
  Object.assign(x, {"col.paleta": ["配色", "已搭配好的颜色。单独改一项就变成“自定义”。", ["自动", "霓虹紫", "火焰", "海洋", "森林", "粉色", "金色", "冰蓝", "灰色", "自定义"]], "col.vista": ["预览", null, null, null, "<div class=\"rxa-prev\"><div><h3>标题</h3><p>应用文字的显示效果。</p></div><button class=\"boton\">主要</button><button class=\"boton sec\">次要</button><button class=\"switch on\" tabindex=\"-1\" aria-hidden=\"true\"></button><div class=\"barra\"><i></i></div></div>"], "col.acento2": ["辅助色", "渐变的另一端。"], "col.panel": ["面板颜色", "卡片、菜单和窗口。"], "col.texto": ["文字颜色", "若在面板上看不清，REX 会调亮或调暗。"], "ui.acento": ["主色", "按钮、菜单和进度条。自动使用当前风格的颜色。"]});
  Object.assign(x, {"nav.modo": ["圣诞装饰", "彩灯、雪花和小帽子。“仅节日期间”为12月1日至1月6日。", ["仅节日期间", "始终", "从不"]], "nav.nieve": ["飘落物", "节日时雪花、彩纸等在菜单后面飘落。"], "nav.colores": ["节日配色", "若未自选颜色，则使用节日配色。"], "nav.luces": ["彩灯", "节日装饰的闪烁方式。", ["柔和闪烁", "常亮"]], "fie.modo": ["节日", "在全球节日和你所在国家的节日，REX 会自动装扮。也可以固定保留一个。", ["按日期", "无", "圣诞节", "新年", "Velitas", "巴兰基亚狂欢节", "20 de julio", "Amor y Amistad", "情人节", "万圣节", "美国独立日", "感恩节", "狂欢节", "5 de julio", "Inti Raymi", "Fiestas Patrias", "25 de Mayo", "9 de Julio"]], "fie.pais": ["节日国家", "REX 庆祝哪个国家的节日。", ["个人资料中的国家", "仅全球节日", "哥伦比亚", "美国", "委内瑞拉", "秘鲁", "阿根廷"]]});
  if (x['idioma.app']) x['idioma.app'][1] = "菜单、提示和应用文字。每种语言首次使用时 REX 会下载本地翻译器（无需密钥），之后可离线使用。";
})(window.RexAjustesIdiomas);
