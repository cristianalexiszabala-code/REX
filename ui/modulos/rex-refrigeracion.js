// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// «Potencia y refrigeración» (en Mi PC): ventiladores, procesador y gráfica al máximo con un botón.
// Rust (potencia_panel / potencia_mantener / potencia_soltar) decide qué sirve; aquí solo se elige y se muestra.
(function (root) {
  "use strict";
  const caja = document.getElementById("rexRefri");
  if (!caja) return;
  const T = root.__TAURI__, LS = "rex-refrigeracion";
  const esc = s => String(s ?? "").replace(/[&<>"]/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
  const avisar = (t, c) => (root.aviso ? root.aviso(t, c) : console.log(t));

  // Textos hechos a mano: en, pt, fr, de, it, ja, ko, zh.
  const TXT = {
    "Potencia y refrigeración": ["Power and cooling", "Potência e refrigeração", "Puissance et refroidissement", "Leistung und Kühlung", "Potenza e raffreddamento", "パワーと冷却", "성능과 냉각", "性能与散热"],
    "Mantén al máximo lo que elijas, sin abrir ningún juego.": ["Keep whatever you choose at maximum, without opening any game.", "Mantenha no máximo o que você escolher, sem abrir nenhum jogo.", "Gardez au maximum ce que vous choisissez, sans ouvrir de jeu.", "Halte das Ausgewählte auf Maximum, ohne ein Spiel zu öffnen.", "Tieni al massimo ciò che scegli, senza aprire alcun gioco.", "ゲームを開かなくても、選んだものを最大に保ちます。", "게임을 열지 않아도 선택한 항목을 최대로 유지합니다.", "无需打开游戏，让所选项目保持最高。"],
    "Ventiladores": ["Fans", "Ventoinhas", "Ventilateurs", "Lüfter", "Ventole", "ファン", "팬", "风扇"],
    "Procesador": ["Processor", "Processador", "Processeur", "Prozessor", "Processore", "プロセッサー", "프로세서", "处理器"],
    "Gráfica": ["Graphics card", "Placa de vídeo", "Carte graphique", "Grafikkarte", "Scheda grafica", "グラフィック", "그래픽", "显卡"],
    "Mantener al máximo": ["Keep at maximum", "Manter no máximo", "Garder au maximum", "Auf Maximum halten", "Tieni al massimo", "最大に保つ", "최대로 유지", "保持最高"],
    "Volver a lo normal": ["Back to normal", "Voltar ao normal", "Revenir à la normale", "Zurück zum Normalzustand", "Torna alla normalità", "通常に戻す", "원래대로", "恢复正常"],
    "Esperando a Windows…": ["Waiting for Windows…", "Aguardando o Windows…", "En attente de Windows…", "Warte auf Windows…", "In attesa di Windows…", "Windows を待っています…", "Windows를 기다리는 중…", "正在等待 Windows…"],
    "Revisando tu equipo…": ["Checking your computer…", "Verificando seu computador…", "Vérification de votre ordinateur…", "Dein Computer wird geprüft…", "Controllo del computer…", "PCを確認しています…", "컴퓨터를 확인하는 중…", "正在检查你的电脑…"],
    "Se apaga solo al cerrar REX, si tocas «Volver a lo normal» o si la gráfica se calienta demasiado. Windows te pedirá permiso.": ["It turns itself off when you close REX, if you press “Back to normal” or if the graphics card gets too hot. Windows will ask for permission.", "Desliga sozinho ao fechar o REX, se você tocar em «Voltar ao normal» ou se a placa de vídeo esquentar demais. O Windows vai pedir permissão.", "Il s'arrête tout seul si vous fermez REX, touchez « Revenir à la normale » ou si la carte graphique chauffe trop. Windows demandera l'autorisation.", "Es schaltet sich ab, wenn du REX schließt, auf „Zurück zum Normalzustand“ tippst oder die Grafikkarte zu heiß wird. Windows fragt nach Erlaubnis.", "Si spegne da solo chiudendo REX, toccando «Torna alla normalità» o se la scheda grafica scalda troppo. Windows chiederà il permesso.", "REXを閉じる、「通常に戻す」を押す、またはグラフィックが熱くなりすぎると自動でオフになります。Windowsが許可を求めます。", "REX를 닫거나 ‘원래대로’를 누르거나 그래픽이 너무 뜨거워지면 자동으로 꺼집니다. Windows가 권한을 요청합니다.", "关闭 REX、点击“恢复正常”或显卡过热时会自动关闭。Windows 会请求权限。"],
    "Hace más ruido. Solo ganas FPS si tu PC se frenaba por calor.": ["It's louder. You only gain FPS if your PC was slowing down from heat.", "Faz mais barulho. Você só ganha FPS se o PC estava travando por calor.", "C'est plus bruyant. Vous ne gagnez des FPS que si votre PC ralentissait à cause de la chaleur.", "Es wird lauter. Mehr FPS gibt es nur, wenn dein PC wegen Hitze gedrosselt hat.", "Fa più rumore. Guadagni FPS solo se il PC rallentava per il calore.", "音は大きくなります。熱で遅くなっていた場合だけFPSが上がります。", "소음이 커집니다. 열 때문에 느려졌을 때만 FPS가 올라갑니다.", "噪音会变大。只有原来因过热降速时，FPS 才会提高。"],
    "¿PC de torre? Los ventiladores de la caja se manejan con Fan Control": ["Desktop tower? Case fans are controlled with Fan Control", "PC de mesa? As ventoinhas do gabinete são controladas com o Fan Control", "PC en tour ? Les ventilateurs du boîtier se règlent avec Fan Control", "Tower-PC? Gehäuselüfter steuert man mit Fan Control", "PC fisso? Le ventole del case si gestiscono con Fan Control", "タワー型PCですか？ケースファンはFan Controlで操作します", "타워 PC인가요? 케이스 팬은 Fan Control로 조절합니다", "台式机？机箱风扇可用 Fan Control 控制"],
    "No pude revisar tu equipo.": ["I couldn't check your computer.", "Não consegui verificar seu computador.", "Je n'ai pas pu vérifier votre ordinateur.", "Ich konnte deinen Computer nicht prüfen.", "Non sono riuscito a controllare il computer.", "PCを確認できませんでした。", "컴퓨터를 확인하지 못했습니다.", "无法检查你的电脑。"],
    "Reintentar": ["Try again", "Tentar de novo", "Réessayer", "Erneut versuchen", "Riprova", "再試行", "다시 시도", "重试"],
    "Extremo + lo que elijas antes de jugar: núcleos rápidos del procesador y overclock suave de la gráfica (+5 %, solo en torre o portátil enchufado). REX te dice qué sirve en tu equipo; se quita al cerrar el juego o si se calienta. Para los ventiladores al máximo, ve a Mi PC.": ["Extreme + whatever you pick before playing: fast processor cores and a mild graphics overclock (+5%, only on a desktop or plugged-in laptop). REX tells you what works on your computer; it's removed when you close the game or if it gets hot. For fans at maximum, go to My PC.", "Extremo + o que você escolher antes de jogar: núcleos rápidos do processador e overclock leve da placa de vídeo (+5 %, só em PC de mesa ou notebook na tomada). O REX diz o que serve no seu computador; sai ao fechar o jogo ou se esquentar. Para as ventoinhas no máximo, vá em Meu PC.", "Extrême + ce que vous choisissez avant de jouer : cœurs rapides du processeur et léger overclocking graphique (+5 %, PC en tour ou portable branché). REX indique ce qui sert sur votre machine ; tout s'annule à la fermeture du jeu ou en cas de chauffe. Pour les ventilateurs au maximum, allez dans Mon PC.", "Extrem + deine Auswahl vor dem Spielen: schnelle Prozessorkerne und sanfte Grafik-Übertaktung (+5 %, nur Tower oder Laptop am Netz). REX sagt, was auf deinem PC wirkt; wird beim Schließen des Spiels oder bei Hitze entfernt. Lüfter auf Maximum findest du unter Mein PC.", "Estremo + ciò che scegli prima di giocare: core veloci del processore e leggero overclock grafico (+5%, solo fisso o portatile collegato). REX ti dice cosa serve sul tuo PC; si toglie chiudendo il gioco o se scalda. Per le ventole al massimo, vai in Il mio PC.", "エクストリームに加えて、プレイ前に選んだ項目：高速コアと軽いグラフィックのオーバークロック（+5%、デスクトップか電源接続中のノートのみ）。効くものはREXが表示し、ゲームを閉じるか熱くなると解除します。ファン最大は「マイPC」で。", "익스트림 + 플레이 전에 고른 항목: 빠른 프로세서 코어와 가벼운 그래픽 오버클럭(+5%, 데스크톱이나 전원 연결 노트북만). REX가 효과 있는 것을 알려주며, 게임을 닫거나 뜨거워지면 해제됩니다. 팬 최대는 ‘내 PC’에서 켜세요.", "极限模式 + 游戏前自选项目：处理器高速核心和显卡轻度超频（+5%，仅限台式机或插电笔记本）。REX 会告诉你哪些有效；关闭游戏或过热时自动取消。风扇全速请到“我的电脑”。"],
  };
  ["en", "pt", "fr", "de", "it", "ja", "ko", "zh"].forEach((l, i) =>
    root.RexIdioma?.sumar(l, Object.fromEntries(Object.entries(TXT).map(([es, v]) => [es, v[i]]))));

  // Sin Tauri: datos de ejemplo para ver la tarjeta.
  let demoActivo = false;
  const demo = {
    potencia_panel: () => ({
      activo: demoActivo, torre: true, enchufado: true, aviso: "Tu gráfica es integrada: comparte calor con el procesador.",
      filas: [
        { id: "vent", nombre: "Ventiladores", detalle: "A toda velocidad mientras esté encendido.", disponible: true },
        { id: "cpu", nombre: "Procesador", detalle: "Sin bajar la velocidad para ahorrar energía.", disponible: true },
        { id: "gpu", nombre: "Gráfica", detalle: "Reloj siempre alto.", disponible: true },
      ],
      lineas: demoActivo ? ["Encendido (demostración)."] : ["Todo está como de fábrica."],
    }),
    potencia_mantener: () => { demoActivo = true; return "Encendido (demostración)."; },
    potencia_soltar: () => { demoActivo = false; return "Todo volvió a lo normal."; },
  };
  const invoke = (c, a) => T ? T.core.invoke(c, a) : Promise.resolve(demo[c]?.(a));

  let datos = null, error = "", ocupado = false, pidiendo = false, otraVez = false;
  const elegidas = () => { try { const v = JSON.parse(localStorage.getItem(LS) || "[]"); return Array.isArray(v) ? v : []; } catch { return []; } };
  const aEncender = () => (datos?.filas || []).filter(f => f.disponible && elegidas().includes(f.id)).map(f => f.id);

  function pintar() {
    const foco = caja.contains(document.activeElement) ? document.activeElement.dataset.f : null;
    let h = `<h2>Potencia y refrigeración</h2><p class="ayuda">Mantén al máximo lo que elijas, sin abrir ningún juego.</p>`;
    if (!datos) {
      h += error
        ? `<p class="ayuda" style="margin-top:10px">No pude revisar tu equipo.</p><p class="ayuda">${esc(error)}</p><div class="botones"><button class="boton sec" data-f="otra">Reintentar</button></div>`
        : `<p class="ayuda" style="margin-top:10px">Revisando tu equipo…</p>`;
    } else {
      const marcadas = elegidas();
      h += (datos.filas || []).map(f => {
        const on = !!f.disponible && marcadas.includes(f.id);
        return `<div class="interruptor"><div${f.disponible ? "" : ' style="opacity:.65"'}>${esc(f.nombre)}<small>${esc(f.detalle)}</small></div>
          <button class="switch${on ? " on" : ""}" role="switch" aria-checked="${on}" aria-label="${esc(f.nombre)}" data-f="${esc(f.id)}"${!f.disponible || datos.activo || ocupado ? " disabled" : ""}${f.disponible ? "" : ' style="opacity:.4;cursor:default"'}></button></div>`;
      }).join("");
      const texto = ocupado ? "Esperando a Windows…" : datos.activo ? "Volver a lo normal" : "Mantener al máximo";
      h += `<div class="botones" style="margin-top:14px"><button class="boton${datos.activo ? " sec" : ""}" data-f="boton" style="font-size:1.1em;padding:.8em 1.6em"${ocupado || (!datos.activo && !aEncender().length) ? " disabled" : ""}>${texto}</button></div>`;
      h += (datos.lineas || []).map(l => `<p class="ayuda" style="margin-top:8px">${esc(l)}</p>`).join("");
      if (datos.aviso) h += `<p style="margin-top:10px;color:var(--warn)">${esc(datos.aviso)}</p>`;
    }
    h += `<p class="ayuda" style="margin-top:14px">Se apaga solo al cerrar REX, si tocas «Volver a lo normal» o si la gráfica se calienta demasiado. Windows te pedirá permiso.</p>
      <p class="ayuda">Hace más ruido. Solo ganas FPS si tu PC se frenaba por calor.</p>`;
    if (datos?.torre) h += `<p class="ayuda" style="margin-top:8px"><a href="#" data-f="fancontrol" style="color:var(--accent)">¿PC de torre? Los ventiladores de la caja se manejan con Fan Control</a></p>`;
    caja.innerHTML = h;
    if (foco) caja.querySelector(`[data-f="${CSS.escape(foco)}"]`)?.focus({ preventScroll: true });
  }

  async function pedir() {
    if (pidiendo) { otraVez = true; return; }
    pidiendo = true;
    try { datos = await invoke("potencia_panel"); error = ""; }
    catch (e) { datos = null; error = String(e); }
    pidiendo = false;
    pintar();
    if (otraVez) { otraVez = false; await pedir(); }
  }

  async function alternar() {
    ocupado = true; pintar();
    try { avisar(await (datos.activo ? invoke("potencia_soltar") : invoke("potencia_mantener", { cosas: aEncender() }))); }
    catch (e) { avisar(String(e), "var(--bad)"); }
    await pedir();
    ocupado = false; pintar();
  }

  caja.addEventListener("click", e => {
    const b = e.target.closest("[data-f]");
    if (!b || b.disabled) return;
    const f = b.dataset.f;
    if (f === "boton") return alternar();
    if (f === "otra") { error = ""; pintar(); return pedir(); }
    if (f === "fancontrol") {
      e.preventDefault();
      if (!T) return root.open("https://github.com/Rem0o/FanControl.Releases", "_blank", "noopener");
      return invoke("abrir_clave", { servicio: "fancontrol" }).catch(err => avisar(String(err), "var(--bad)"));
    }
    const v = elegidas();
    localStorage.setItem(LS, JSON.stringify(v.includes(f) ? v.filter(x => x !== f) : [...v, f]));
    pintar();
  });

  // Solo se revisa el equipo cuando se ve Mi PC (abre los controladores de la gráfica).
  const pag = document.getElementById("pag-monitor"), seVe = () => pag.classList.contains("visible");
  let veia = false;
  const mirar = () => { const ve = seVe(); if (ve && !veia) pedir(); veia = ve; };
  new MutationObserver(mirar).observe(pag, { attributes: true, attributeFilter: ["class"] });
  T?.event?.listen("potencia-panel", () => { if (seVe()) pedir(); });
  pintar();
  mirar();
})(window);
