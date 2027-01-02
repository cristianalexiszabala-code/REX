/* REX móvil · textos principales en 8 idiomas, hechos a mano. Una línea por texto:
 * español | en | pt | fr | de | it | ja | ko | zh. Lo que no está aquí lo traduce el PC (si está conectado)
 * con su traductor local y queda guardado en el teléfono. Se carga solo si no se usa español. Firmado: CAZU */
(function () {
  "use strict";
  const L = ["en", "pt", "fr", "de", "it", "ja", "ko", "zh"], D = (window.RexIdiomaDic = Object.fromEntries(L.map(l => [l, {}])));
  `Partidas al día solas|Automatic save sync|Saves sincronizados sozinhos|Sauvegardes à jour toutes seules|Spielstände automatisch abgleichen|Salvataggi sempre aggiornati|セーブの自動同期|세이브 자동 동기화|存档自动同步
Se hacen al llegar al wifi de la casa.|They sync when you get on your home Wi-Fi.|São feitos ao chegar no Wi-Fi de casa.|Elles se font en arrivant sur le Wi-Fi de la maison.|Sie werden im WLAN zu Hause abgeglichen.|Si aggiornano quando arrivi al Wi-Fi di casa.|自宅のWi-Fiにつながると同期します。|집 와이파이에 연결되면 동기화됩니다.|连上家里的 Wi-Fi 时同步。
🔄 Poner al día ahora|🔄 Sync now|🔄 Sincronizar agora|🔄 Mettre à jour maintenant|🔄 Jetzt abgleichen|🔄 Aggiorna ora|🔄 今すぐ同期|🔄 지금 동기화|🔄 立即同步
Esta partida avanzó en los dos|This save moved forward on both|Este save avançou nos dois|Cette sauvegarde a avancé des deux côtés|Dieser Spielstand ist auf beiden weiter|Questo salvataggio è avanzato su entrambi|このセーブは両方で進んでいます|이 세이브는 양쪽에서 진행됐습니다|两边的存档都有新进度
Tus dos copias no son la misma versión|Your two copies are not the same version|Suas duas cópias não são a mesma versão|Tes deux copies ne sont pas la même version|Deine zwei Kopien sind nicht dieselbe Version|Le due copie non sono la stessa versione|2つのコピーはバージョンが違います|두 사본의 버전이 다릅니다|两份游戏版本不同
De lo que se reemplace queda una copia.|A backup of whatever gets replaced is kept.|Fica uma cópia do que for substituído.|Une copie de ce qui est remplacé est gardée.|Vom Ersetzten bleibt eine Kopie.|Di ciò che viene sostituito resta una copia.|置き換えた分はバックアップが残ります。|바꾼 것은 백업이 남습니다.|被替换的内容会保留备份。
📱 La del celular|📱 The phone one|📱 O do celular|📱 Celle du téléphone|📱 Die vom Handy|📱 Quello del telefono|📱 スマホの方|📱 휴대폰 것|📱 手机上的
💻 La del PC|💻 The PC one|💻 O do PC|💻 Celle du PC|💻 Die vom PC|💻 Quello del PC|💻 PCの方|💻 PC 것|💻 电脑上的
Pasar igual|Transfer anyway|Passar mesmo assim|Transférer quand même|Trotzdem übertragen|Passa comunque|それでも転送|그래도 옮기기|仍然传输
No pasar|Don't transfer|Não passar|Ne pas transférer|Nicht übertragen|Non passare|転送しない|옮기지 않기|不传输
Después|Later|Depois|Plus tard|Später|Dopo|後で|나중에|以后
Hay partidas que elegir|There are saves to choose|Há saves para escolher|Il y a des sauvegardes à choisir|Es gibt Spielstände zur Auswahl|Ci sono salvataggi da scegliere|選ぶセーブがあります|골라야 할 세이브가 있습니다|有存档需要选择
✓ Las partidas ya están al día|✓ Saves are already up to date|✓ Os saves já estão em dia|✓ Les sauvegardes sont à jour|✓ Spielstände sind aktuell|✓ I salvataggi sono aggiornati|✓ セーブは最新です|✓ 세이브가 최신입니다|✓ 存档已是最新
Este archivo tiene clave|This file has a password|Este arquivo tem senha|Ce fichier a un mot de passe|Diese Datei hat ein Passwort|Questo file ha una password|このファイルにはパスワードがあります|이 파일에는 비밀번호가 있습니다|这个文件有密码
Esa clave no abre|That password doesn't open it|Essa senha não abre|Ce mot de passe n'ouvre pas|Dieses Passwort öffnet sie nicht|Quella password non apre|そのパスワードでは開けません|그 비밀번호로는 열 수 없습니다|密码不对
Clave|Password|Senha|Mot de passe|Passwort|Password|パスワード|비밀번호|密码
Ver la clave|Show password|Ver a senha|Voir le mot de passe|Passwort anzeigen|Mostra password|パスワードを表示|비밀번호 보기|显示密码
Abrir|Open|Abrir|Ouvrir|Öffnen|Apri|開く|열기|打开
Cerrar|Close|Fechar|Fermer|Schließen|Chiudi|閉じる|닫기|关闭
Jugar|Play|Jogar|Jouer|Spielen|Gioca|プレイ|플레이|游玩
Trucos|Cheats|Truques|Triches|Cheats|Trucchi|チート|치트|作弊
Juegos|Games|Jogos|Jeux|Spiele|Giochi|ゲーム|게임|游戏
Partidas|Saves|Saves|Parties|Spielstände|Salvataggi|セーブ|세이브|存档
Traducir|Translate|Traduzir|Traduire|Übersetzen|Traduci|翻訳|번역|翻译
Teléfono|Phone|Celular|Téléphone|Handy|Telefono|スマホ|휴대폰|手机
Traducir aquí|Translate here|Traduzir aqui|Traduire ici|Hier übersetzen|Traduci qui|ここで翻訳|여기서 번역|在此翻译
Controla REX de tu PC desde aquí: trucos, guardados, juegos y traducciones.|Control REX on your PC from here: cheats, saves, games and translations.|Controle o REX do seu PC daqui: truques, saves, jogos e traduções.|Contrôlez REX sur votre PC d'ici : triches, sauvegardes, jeux et traductions.|Steuere REX auf deinem PC von hier: Cheats, Spielstände, Spiele und Übersetzungen.|Controlla REX del tuo PC da qui: trucchi, salvataggi, giochi e traduzioni.|PC の REX をここから操作：チート、セーブ、ゲーム、翻訳。|PC의 REX를 여기서 조작하세요: 치트, 세이브, 게임, 번역.|在这里控制电脑上的 REX：作弊、存档、游戏和翻译。
Dirección del PC|PC address|Endereço do PC|Adresse du PC|PC-Adresse|Indirizzo del PC|PC のアドレス|PC 주소|电脑地址
Buscar mi PC en el Wi-Fi|Find my PC on Wi-Fi|Procurar meu PC no Wi-Fi|Chercher mon PC sur le Wi-Fi|Meinen PC im WLAN suchen|Cerca il mio PC sul Wi-Fi|Wi-Fi で PC を探す|Wi-Fi에서 내 PC 찾기|在 Wi-Fi 中查找我的电脑
Escanear QR|Scan QR|Ler QR|Scanner le QR|QR scannen|Scansiona QR|QR を読み取る|QR 스캔|扫描二维码
PIN (lo ves en REX del PC › Celular)|PIN (shown in REX on the PC › Phone)|PIN (aparece no REX do PC › Celular)|PIN (visible dans REX sur le PC › Téléphone)|PIN (steht in REX am PC › Handy)|PIN (lo vedi in REX sul PC › Telefono)|PIN（PC の REX › スマホ に表示）|PIN (PC의 REX › 휴대폰에 표시)|PIN（见电脑端 REX › 手机）
Conectar|Connect|Conectar|Connecter|Verbinden|Connetti|接続|연결|连接
Conectando…|Connecting…|Conectando…|Connexion…|Verbinde…|Connessione…|接続中…|연결 중…|正在连接…
Tutorial: cómo conectar paso a paso|Tutorial: how to connect step by step|Tutorial: como conectar passo a passo|Tutoriel : se connecter pas à pas|Anleitung: Schritt für Schritt verbinden|Tutorial: come connettersi passo dopo passo|チュートリアル：接続の手順|튜토리얼: 단계별 연결 방법|教程：逐步连接
Usar solo el teléfono|Use only the phone|Usar só o celular|Utiliser seulement le téléphone|Nur das Handy verwenden|Usa solo il telefono|スマホだけで使う|휴대폰만 사용|仅使用手机
Solo funciona en la red de tu casa. Tu PC y este equipo (teléfono o tele) deben estar en el mismo Wi-Fi.|It only works on your home network. Your PC and this device (phone or TV) must be on the same Wi-Fi.|Só funciona na rede da sua casa. O PC e este aparelho (celular ou TV) devem estar no mesmo Wi-Fi.|Fonctionne uniquement sur votre réseau domestique. Le PC et cet appareil (téléphone ou télé) doivent être sur le même Wi-Fi.|Funktioniert nur in deinem Heimnetz. PC und dieses Gerät (Handy oder TV) müssen im selben WLAN sein.|Funziona solo nella rete di casa. Il PC e questo dispositivo (telefono o TV) devono essere sullo stesso Wi-Fi.|自宅のネットワークでのみ使えます。PC とこの端末（スマホやテレビ）を同じ Wi-Fi に接続してください。|집 네트워크에서만 작동합니다. PC와 이 기기(휴대폰 또는 TV)가 같은 Wi-Fi에 있어야 합니다.|仅在家庭网络中可用。电脑和本设备（手机或电视）必须在同一个 Wi-Fi 中。
Abre REX en el PC|Open REX on the PC|Abra o REX no PC|Ouvrez REX sur le PC|Öffne REX am PC|Apri REX sul PC|PC で REX を開く|PC에서 REX 열기|在电脑上打开 REX
Entra en Celular|Open Phone|Entre em Celular|Ouvre Téléphone|Öffne Handy|Apri Telefono|「スマホ」を開く|휴대폰을 여세요|打开“手机”
Escanea el QR o pon el PIN|Scan the QR or enter the PIN|Leia o QR ou digite o PIN|Scannez le QR ou saisissez le PIN|QR scannen oder PIN eingeben|Scansiona il QR o inserisci il PIN|QR を読み取るか PIN を入力|QR을 스캔하거나 PIN 입력|扫描二维码或输入 PIN
Versión nueva|New version|Nova versão|Nouvelle version|Neue Version|Nuova versione|新しいバージョン|새 버전|新版本
Hay una versión nueva de REX|There is a new version of REX|Há uma nova versão do REX|Une nouvelle version de REX est disponible|Es gibt eine neue REX-Version|C'è una nuova versione di REX|REX の新しいバージョンがあります|REX 새 버전이 있습니다|REX 有新版本
Actualizar|Update|Atualizar|Mettre à jour|Aktualisieren|Aggiorna|更新|업데이트|更新
Ver novedades|See what's new|Ver novidades|Voir les nouveautés|Neuigkeiten ansehen|Vedi novità|更新内容を見る|새로운 기능 보기|查看新内容
En este teléfono|On this phone|Neste celular|Sur ce téléphone|Auf diesem Handy|Su questo telefono|このスマホで|이 휴대폰에서|在这部手机上
Juega y traduce sin el PC|Play and translate without the PC|Jogue e traduza sem o PC|Jouez et traduisez sans le PC|Spielen und übersetzen ohne PC|Gioca e traduci senza il PC|PC なしでプレイ・翻訳|PC 없이 플레이하고 번역하기|无需电脑即可游玩和翻译
Agregar juego (.zip, .rar, .7z o .exe)|Add game (.zip, .rar, .7z or .exe)|Adicionar jogo (.zip, .rar, .7z ou .exe)|Ajouter un jeu (.zip, .rar, .7z ou .exe)|Spiel hinzufügen (.zip, .rar, .7z oder .exe)|Aggiungi gioco (.zip, .rar, .7z o .exe)|ゲームを追加（.zip、.7z、.exe）|게임 추가 (.zip, .rar, .7z 또는 .exe)|添加游戏（.zip、.7z 或 .exe）
Mis juegos|My games|Meus jogos|Mes jeux|Meine Spiele|I miei giochi|マイゲーム|내 게임|我的游戏
Sigue jugando|Keep playing|Continue jogando|Reprendre la partie|Weiterspielen|Continua a giocare|続きから遊ぶ|이어서 하기|继续游玩
Toca «Agregar juego» y elige el que descargaste.|Tap “Add game” and pick the one you downloaded.|Toque em «Adicionar jogo» e escolha o que você baixou.|Touchez « Ajouter un jeu » et choisissez celui que vous avez téléchargé.|Tippe auf „Spiel hinzufügen“ und wähle das heruntergeladene Spiel.|Tocca «Aggiungi gioco» e scegli quello che hai scaricato.|「ゲームを追加」をタップして、ダウンロードしたゲームを選んでください。|「게임 추가」를 눌러 다운로드한 게임을 고르세요.|点击“添加游戏”，选择你下载的游戏。
Último que jugaste|Last one you played|Último que você jogou|Dernier jeu lancé|Zuletzt gespielt|L’ultimo a cui hai giocato|最後に遊んだゲーム|마지막으로 한 게임|最近玩过
Borrar juego|Delete game|Apagar jogo|Supprimer le jeu|Spiel löschen|Elimina gioco|ゲームを削除|게임 삭제|删除游戏
Borrar juego · {0} MB|Delete game · {0} MB|Apagar jogo · {0} MB|Supprimer le jeu · {0} MB|Spiel löschen · {0} MB|Elimina gioco · {0} MB|ゲームを削除 · {0} MB|게임 삭제 · {0} MB|删除游戏 · {0} MB
Borrar juego · {0} GB|Delete game · {0} GB|Apagar jogo · {0} GB|Supprimer le jeu · {0} GB|Spiel löschen · {0} GB|Elimina gioco · {0} GB|ゲームを削除 · {0} GB|게임 삭제 · {0} GB|删除游戏 · {0} GB
Borrar archivo|Delete file|Apagar arquivo|Supprimer le fichier|Datei löschen|Elimina file|ファイルを削除|파일 삭제|删除文件
Borrar también mis partidas de este juego|Also delete my saves for this game|Apagar também meus saves deste jogo|Supprimer aussi mes sauvegardes de ce jeu|Auch meine Spielstände dieses Spiels löschen|Elimina anche i miei salvataggi di questo gioco|このゲームのセーブも削除|이 게임의 세이브도 삭제|同时删除此游戏的存档
Borrar también mis {0} partidas|Also delete my {0} saves|Apagar também meus {0} saves|Supprimer aussi mes {0} sauvegardes|Auch meine {0} Spielstände löschen|Elimina anche i miei {0} salvataggi|セーブ {0} 件も削除|내 세이브 {0}개도 삭제|同时删除我的 {0} 个存档
Este juego no tiene partidas guardadas.|This game has no saves.|Este jogo não tem saves.|Ce jeu n’a pas de sauvegardes.|Dieses Spiel hat keine Spielstände.|Questo gioco non ha salvataggi.|このゲームにはセーブがありません。|이 게임에는 세이브가 없습니다.|此游戏没有存档。
Este juego|This game|Este jogo|Ce jeu|Dieses Spiel|Questo gioco|このゲーム|이 게임|此游戏
Quitar de la lista|Remove from list|Tirar da lista|Retirer de la liste|Aus der Liste entfernen|Togli dall’elenco|リストから外す|목록에서 빼기|从列表中移除
Solo quitarlo de la lista|Only remove it from the list|Só tirar da lista|Seulement le retirer de la liste|Nur aus der Liste entfernen|Toglilo solo dall’elenco|リストから外すだけ|목록에서만 빼기|仅从列表中移除
Quitarlo de la lista|Remove it from the list|Tirar da lista|Le retirer de la liste|Aus der Liste entfernen|Toglilo dall’elenco|リストから外す|목록에서 빼기|从列表中移除
Volver a mostrar|Show again|Mostrar de novo|Afficher à nouveau|Wieder anzeigen|Mostra di nuovo|もう一度表示|다시 표시|重新显示
No se puede recuperar.|It can't be recovered.|Não dá para recuperar.|Impossible de le récupérer.|Kann nicht wiederhergestellt werden.|Non si può recuperare.|元に戻せません。|복구할 수 없습니다.|无法恢复。
Android no deja que REX borre ese archivo|Android won't let REX delete that file|O Android não deixa o REX apagar esse arquivo|Android n’autorise pas REX à supprimer ce fichier|Android lässt REX diese Datei nicht löschen|Android non permette a REX di eliminare quel file|Android が REX による削除を許可しません|Android가 REX의 파일 삭제를 허용하지 않습니다|Android 不允许 REX 删除该文件
Bórralo con la app Archivos de tu celular.|Delete it with your phone's Files app.|Apague com o app Arquivos do celular.|Supprimez-le avec l’appli Fichiers du téléphone.|Lösche sie mit der Dateien-App deines Handys.|Eliminalo con l’app File del telefono.|スマホのファイルアプリで削除してください。|휴대폰의 파일 앱에서 삭제하세요.|请用手机的“文件”应用删除。
Agregar|Add|Adicionar|Ajouter|Hinzufügen|Aggiungi|追加|추가|添加
Agregar juego|Add game|Adicionar jogo|Ajouter un jeu|Spiel hinzufügen|Aggiungi gioco|ゲームを追加|게임 추가|添加游戏
Quitar fondo|Remove background|Tirar o fundo|Retirer le fond|Hintergrund entfernen|Togli sfondo|背景を外す|배경 제거|移除背景
Mis juegos de PS{0} · {1}|My PS{0} games · {1}|Meus jogos de PS{0} · {1}|Mes jeux PS{0} · {1}|Meine PS{0}-Spiele · {1}|I miei giochi PS{0} · {1}|PS{0} のゲーム · {1}|내 PS{0} 게임 · {1}|我的 PS{0} 游戏 · {1}
Mis juegos de PSP · {0}|My PSP games · {0}|Meus jogos de PSP · {0}|Mes jeux PSP · {0}|Meine PSP-Spiele · {0}|I miei giochi PSP · {0}|PSP のゲーム · {0}|내 PSP 게임 · {0}|我的 PSP 游戏 · {0}
Aún no hay juegos en el teléfono.|No games on the phone yet.|Ainda não há jogos no celular.|Pas encore de jeux sur le téléphone.|Noch keine Spiele auf dem Handy.|Ancora nessun gioco sul telefono.|スマホにはまだゲームがありません。|휴대폰에 아직 게임이 없습니다.|手机上还没有游戏。
Tu PC|Your PC|Seu PC|Votre PC|Dein PC|Il tuo PC|あなたの PC|내 PC|你的电脑
Pasa tus partidas del PC al celular y del celular al PC, y sigue donde ibas. También usas sus trucos y traducciones desde aquí.|Move your saves between PC and phone and carry on where you left off. You can also use its cheats and translations from here.|Passe seus saves entre o PC e o celular e continue de onde parou. Também dá para usar os truques e traduções daqui.|Transférez vos parties entre le PC et le téléphone et reprenez où vous en étiez. Ses triches et traductions sont aussi accessibles d'ici.|Übertrage Spielstände zwischen PC und Handy und mach da weiter, wo du warst. Auch Cheats und Übersetzungen nutzt du von hier.|Sposta i salvataggi tra PC e telefono e riprendi da dove eri. Da qui usi anche i suoi trucchi e le traduzioni.|PC とスマホの間でセーブを移し、続きから遊べます。チートや翻訳もここから使えます。|PC와 휴대폰 사이에 세이브를 옮겨 이어서 하세요. 치트와 번역도 여기서 쓸 수 있습니다.|在电脑和手机之间传输存档，继续之前的进度。也可以在这里使用作弊和翻译。
🔌 Desconectar del PC|🔌 Disconnect from PC|🔌 Desconectar do PC|🔌 Déconnecter du PC|🔌 Vom PC trennen|🔌 Scollega dal PC|🔌 PC から切断|🔌 PC 연결 끊기|🔌 断开电脑
🔌 Desconectar|🔌 Disconnect|🔌 Desconectar|🔌 Déconnecter|🔌 Trennen|🔌 Scollega|🔌 切断|🔌 연결 끊기|🔌 断开
🔗 Conectar otra vez|🔗 Connect again|🔗 Conectar de novo|🔗 Reconnecter|🔗 Wieder verbinden|🔗 Collega di nuovo|🔗 再接続|🔗 다시 연결|🔗 重新连接
Conectar otro PC|Connect another PC|Conectar outro PC|Connecter un autre PC|Anderen PC verbinden|Collega un altro PC|別の PC に接続|다른 PC 연결|连接其他电脑
Desconectado del PC|Disconnected from PC|Desconectado do PC|Déconnecté du PC|Vom PC getrennt|Scollegato dal PC|PC から切断しました|PC 연결이 끊어졌습니다|已断开电脑
Conectar con mi PC|Connect to my PC|Conectar ao meu PC|Connecter à mon PC|Mit meinem PC verbinden|Connetti al mio PC|PC に接続|내 PC에 연결|连接我的电脑
Qué necesito descargar|What I need to download|O que preciso baixar|Ce que je dois télécharger|Was ich herunterladen muss|Cosa devo scaricare|必要なダウンロード|다운로드할 것|我需要下载什么
Tutorial: conectar con PC o Mac|Tutorial: connect to PC or Mac|Tutorial: conectar ao PC ou Mac|Tutoriel : connecter au PC ou au Mac|Anleitung: mit PC oder Mac verbinden|Tutorial: connetti a PC o Mac|チュートリアル：PC や Mac に接続|튜토리얼: PC 또는 Mac 연결|教程：连接电脑或 Mac
Buscar versión nueva de REX|Check for a new version of REX|Procurar nova versão do REX|Chercher une nouvelle version de REX|Nach neuer REX-Version suchen|Cerca una nuova versione di REX|REX の新しいバージョンを確認|REX 새 버전 확인|检查 REX 新版本
Traducir en el teléfono|Translate on the phone|Traduzir no celular|Traduire sur le téléphone|Auf dem Handy übersetzen|Traduci sul telefono|スマホで翻訳|휴대폰에서 번역|在手机上翻译
Traductor|Translator|Tradutor|Traducteur|Übersetzer|Traduttore|翻訳エンジン|번역기|翻译器
Modelo|Model|Modelo|Modèle|Modell|Modello|モデル|모델|模型
Si falla, seguir con|If it fails, continue with|Se falhar, seguir com|En cas d'échec, continuer avec|Bei Fehler weiter mit|Se fallisce, continua con|失敗したら次を使う|실패하면 이어서|失败时改用
Nadie (detenerse)|Nobody (stop)|Ninguém (parar)|Personne (arrêter)|Niemandem (anhalten)|Nessuno (fermati)|なし（停止）|없음 (중지)|无（停止）
Probar|Test|Testar|Tester|Testen|Prova|テスト|테스트|测试
Listo para empezar.|Ready to start.|Pronto para começar.|Prêt à commencer.|Bereit zum Start.|Pronto per iniziare.|開始できます。|시작할 준비가 됐습니다.|准备开始。
Poner en el juego|Put it in the game|Colocar no jogo|Mettre dans le jeu|Ins Spiel einsetzen|Metti nel gioco|ゲームに適用|게임에 적용|应用到游戏
Volver al original|Back to the original|Voltar ao original|Revenir à l'original|Zum Original zurück|Torna all'originale|元に戻す|원본으로 되돌리기|恢复原文
Volver|Back|Voltar|Retour|Zurück|Indietro|戻る|뒤로|返回
Jugando en el PC|Playing on the PC|Jogando no PC|En jeu sur le PC|Läuft am PC|In gioco sul PC|PC でプレイ中|PC에서 플레이 중|正在电脑上游玩
Ningún juego abierto|No game open|Nenhum jogo aberto|Aucun jeu ouvert|Kein Spiel geöffnet|Nessun gioco aperto|開いているゲームはありません|열린 게임 없음|没有打开的游戏
Jugar aquí|Play here|Jogar aqui|Jouer ici|Hier spielen|Gioca qui|ここでプレイ|여기서 플레이|在此游玩
Comprobar|Check|Verificar|Vérifier|Prüfen|Controlla|確認|확인|检查
¿Qué necesito?|What do I need?|Do que preciso?|De quoi ai-je besoin ?|Was brauche ich?|Cosa mi serve?|何が必要？|무엇이 필요한가요?|我需要什么？
Lo que necesitas descargar|What you need to download|O que você precisa baixar|Ce qu'il faut télécharger|Was du herunterladen musst|Cosa devi scaricare|必要なダウンロード|다운로드해야 할 것|你需要下载的内容
Seguir jugando|Keep playing|Continuar jogando|Continuer à jouer|Weiterspielen|Continua a giocare|続きをプレイ|이어서 플레이|继续游玩
Toca atrás otra vez para salir de REX|Press back again to leave REX|Toque em voltar de novo para sair do REX|Appuie encore sur retour pour quitter REX|Noch einmal Zurück drücken, um REX zu verlassen|Premi di nuovo indietro per uscire da REX|もう一度「戻る」を押すと REX を終了します|뒤로를 한 번 더 누르면 REX에서 나갑니다|再按一次返回即可退出 REX
Aún no has jugado nada con REX.|You haven't played anything with REX yet.|Você ainda não jogou nada com o REX.|Vous n'avez encore rien joué avec REX.|Du hast mit REX noch nichts gespielt.|Non hai ancora giocato a nulla con REX.|REX でまだ何もプレイしていません。|아직 REX로 플레이한 게임이 없습니다.|你还没有用 REX 玩过游戏。
Trucos en vivo|Live cheats|Truques ao vivo|Triches en direct|Live-Cheats|Trucchi dal vivo|リアルタイムチート|실시간 치트|实时作弊
Elige el juego abierto|Choose the open game|Escolha o jogo aberto|Choisissez le jeu ouvert|Wähle das geöffnete Spiel|Scegli il gioco aperto|開いているゲームを選択|열린 게임 선택|选择已打开的游戏
Usar|Use|Usar|Utiliser|Verwenden|Usa|使う|사용|使用
Soltar juego|Release game|Soltar jogo|Libérer le jeu|Spiel trennen|Rilascia gioco|ゲームを解除|게임 연결 해제|断开游戏
Número|Number|Número|Nombre|Zahl|Numero|数値|숫자|数字
Buscar|Search|Buscar|Chercher|Suchen|Cerca|検索|검색|搜索
Filtrar|Filter|Filtrar|Filtrer|Filtern|Filtra|絞り込み|필터|筛选
Subió|Went up|Subiu|A augmenté|Gestiegen|Aumentato|増えた|증가|增加了
Bajó|Went down|Caiu|A diminué|Gesunken|Diminuito|減った|감소|减少了
Igual|Same|Igual|Identique|Gleich|Uguale|同じ|같음|相同
Tus trucos de este juego|Your cheats for this game|Seus truques deste jogo|Vos triches pour ce jeu|Deine Cheats für dieses Spiel|I tuoi trucchi per questo gioco|このゲームのチート|이 게임의 내 치트|此游戏的作弊
Buscar juego…|Search game…|Buscar jogo…|Chercher un jeu…|Spiel suchen…|Cerca gioco…|ゲームを検索…|게임 검색…|搜索游戏…
No hay juegos. Agrégalos en REX del PC.|No games. Add them in REX on the PC.|Não há jogos. Adicione no REX do PC.|Aucun jeu. Ajoutez-les dans REX sur le PC.|Keine Spiele. Füge sie in REX am PC hinzu.|Nessun gioco. Aggiungili in REX sul PC.|ゲームがありません。PC の REX で追加してください。|게임이 없습니다. PC의 REX에서 추가하세요.|没有游戏。请在电脑端 REX 中添加。
Editar partida guardada|Edit saved game|Editar save|Modifier une sauvegarde|Spielstand bearbeiten|Modifica salvataggio|セーブデータを編集|세이브 편집|编辑存档
Elige un juego en la Biblioteca|Choose a game in the Library|Escolha um jogo na Biblioteca|Choisissez un jeu dans la bibliothèque|Wähle ein Spiel in der Bibliothek|Scegli un gioco nella Libreria|ライブラリでゲームを選択|라이브러리에서 게임 선택|在游戏库中选择游戏
REX hace una copia antes de cambiar nada. Cierra la partida en el juego antes de guardar.|REX makes a backup before changing anything. Close the save in the game before saving.|O REX faz uma cópia antes de mudar algo. Feche o save no jogo antes de salvar.|REX fait une copie avant tout changement. Fermez la partie dans le jeu avant d'enregistrer.|REX legt vor jeder Änderung eine Kopie an. Schließe den Spielstand im Spiel, bevor du speicherst.|REX fa una copia prima di cambiare qualcosa. Chiudi la partita nel gioco prima di salvare.|変更前に必ずバックアップを作ります。保存する前にゲーム側のデータを閉じてください。|REX는 변경 전에 백업을 만듭니다. 저장하기 전에 게임에서 세이브를 닫으세요.|REX 在更改前会先备份。保存前请在游戏中关闭该存档。
Deshacer último|Undo last|Desfazer último|Annuler le dernier|Letztes rückgängig|Annulla ultimo|直前を元に戻す|마지막 작업 취소|撤销上一次
Guardar cambios|Save changes|Salvar alterações|Enregistrer|Änderungen speichern|Salva modifiche|変更を保存|변경 사항 저장|保存更改
Traducción en el PC|Translation on the PC|Tradução no PC|Traduction sur le PC|Übersetzung am PC|Traduzione sul PC|PC での翻訳|PC에서 번역|电脑端翻译
Nada traduciéndose ahora|Nothing translating now|Nada sendo traduzido agora|Aucune traduction en cours|Gerade keine Übersetzung|Nessuna traduzione in corso|現在翻訳中のものはありません|번역 중인 항목 없음|当前没有翻译任务
Empieza una traducción en REX del PC y aquí verás cómo va.|Start a translation in REX on the PC and follow it here.|Comece uma tradução no REX do PC e acompanhe aqui.|Lancez une traduction dans REX sur le PC et suivez-la ici.|Starte eine Übersetzung in REX am PC und verfolge sie hier.|Avvia una traduzione in REX sul PC e seguila qui.|PC の REX で翻訳を始めると、ここで進み具合が見られます。|PC의 REX에서 번역을 시작하면 여기서 진행 상황을 볼 수 있습니다.|在电脑端 REX 开始翻译后，可在此查看进度。
Pausar|Pause|Pausar|Pause|Pause|Pausa|一時停止|일시정지|暂停
Cancelar|Cancel|Cancelar|Annuler|Abbrechen|Annulla|キャンセル|취소|取消
Seguir usando REX|Keep using REX|Continuar usando o REX|Continuer à utiliser REX|REX weiter nutzen|Continua a usare REX|REX を使い続ける|REX 계속 사용|继续使用 REX
Ver el envío en grande|Show the transfer full size|Ver o envio em tela grande|Afficher l’envoi en grand|Übertragung groß anzeigen|Mostra l’invio in grande|転送を大きく表示|전송 크게 보기|放大查看传输
Terminando de guardar…|Finishing saving…|Terminando de salvar…|Fin de l’enregistrement…|Speichern wird abgeschlossen…|Fine del salvataggio…|保存を仕上げています…|저장 마무리 중…|正在完成保存…
✓ Listo|✓ Done|✓ Pronto|✓ Terminé|✓ Fertig|✓ Fatto|✓ 完了|✓ 완료|✓ 完成
Últimas frases|Latest lines|Últimas frases|Dernières phrases|Letzte Sätze|Ultime frasi|最近の文|최근 문장|最近的句子
Botones|Buttons|Botões|Boutons|Tasten|Pulsanti|ボタン|버튼|按键
Teclado|Keyboard|Teclado|Clavier|Tastatur|Tastiera|キーボード|키보드|键盘
Pantalla|Screen|Tela|Écran|Bildschirm|Schermo|画面|화면|屏幕
Informe|Report|Relatório|Rapport|Bericht|Rapporto|レポート|보고서|报告
Atrás|Back|Voltar|Retour|Zurück|Indietro|戻る|뒤로|返回
Salir|Exit|Sair|Quitter|Beenden|Esci|終了|나가기|退出
Controles|Controls|Controles|Commandes|Steuerung|Comandi|操作|조작|操作控制
Atrás del juego|Game back|Voltar no jogo|Retour du jeu|Zurück im Spiel|Indietro nel gioco|ゲーム内で戻る|게임에서 뒤로|游戏内返回
Listo|Done|Pronto|OK|Fertig|Fatto|完了|완료|完成
Editar partidas|Edit saves|Editar saves|Modifier les parties|Spielstände bearbeiten|Modifica salvataggi|セーブを編集|세이브 편집|编辑存档
Abrir en el PC|Open on the PC|Abrir no PC|Ouvrir sur le PC|Am PC öffnen|Apri sul PC|PC で開く|PC에서 열기|在电脑上打开
Pasar juego o partidas al teléfono|Send game or saves to the phone|Passar jogo ou saves ao celular|Envoyer le jeu ou les parties au téléphone|Spiel oder Spielstände aufs Handy übertragen|Passa gioco o salvataggi al telefono|ゲームやセーブをスマホへ送る|게임이나 세이브를 휴대폰으로 보내기|将游戏或存档传到手机
Partidas con el PC|Saves with the PC|Saves com o PC|Parties avec le PC|Spielstände mit dem PC|Salvataggi con il PC|PC とセーブ同期|PC와 세이브 주고받기|与电脑同步存档
Enviar al PC|Send to PC|Enviar ao PC|Envoyer au PC|An PC senden|Invia al PC|PC へ送る|PC로 보내기|发送到电脑
Carpeta y ajustes|Folder and settings|Pasta e ajustes|Dossier et réglages|Ordner und Einstellungen|Cartella e impostazioni|フォルダーと設定|폴더와 설정|文件夹和设置
Nombre|Name|Nome|Nom|Name|Nome|名前|이름|名称
Portada|Cover|Capa|Jaquette|Cover|Copertina|カバー|표지|封面
Quitar portada|Remove cover|Remover capa|Retirer la jaquette|Cover entfernen|Rimuovi copertina|カバーを外す|표지 제거|移除封面
Borrar del teléfono|Delete from phone|Apagar do celular|Supprimer du téléphone|Vom Handy löschen|Elimina dal telefono|スマホから削除|휴대폰에서 삭제|从手机删除
Ajustes|Settings|Ajustes|Réglages|Einstellungen|Impostazioni|設定|설정|设置
Ajustes de REX|REX settings|Ajustes do REX|Réglages de REX|REX-Einstellungen|Impostazioni di REX|REX の設定|REX 설정|REX 设置
Fondo y estilo|Background and style|Fundo e estilo|Fond et style|Hintergrund und Stil|Sfondo e stile|背景とスタイル|배경과 스타일|背景和样式
Idioma|Language|Idioma|Langue|Sprache|Lingua|言語|언어|语言
Tamaño de letra|Text size|Tamanho do texto|Taille du texte|Schriftgröße|Dimensione del testo|文字の大きさ|글자 크기|字体大小
Botones del juego|Game buttons|Botões do jogo|Boutons du jeu|Spieltasten|Pulsanti del gioco|ゲームのボタン|게임 버튼|游戏按键
Tamaño de los botones al jugar|Button size while playing|Tamanho dos botões ao jogar|Taille des boutons en jeu|Größe der Tasten beim Spielen|Dimensione dei pulsanti in gioco|プレイ中のボタンの大きさ|플레이 중 버튼 크기|游玩时的按键大小
Vibrar al tocar|Vibrate on touch|Vibrar ao tocar|Vibrer au toucher|Beim Tippen vibrieren|Vibra al tocco|タッチで振動|터치 시 진동|触摸时振动
Sonido al pasar archivos|Sound when transferring files|Som ao transferir arquivos|Son lors du transfert de fichiers|Ton beim Übertragen von Dateien|Suono durante il trasferimento dei file|ファイル転送時の音|파일 전송 소리|传输文件时的声音
Ahorro de batería|Battery saver|Economia de bateria|Économie de batterie|Energiesparen|Risparmio batteria|バッテリー節約|배터리 절약|省电
Fondo quieto, sin efectos ni mascota, y los juegos empiezan en modo Ahorro.|Still background, no effects or pet, and games start in Saver mode.|Fundo parado, sem efeitos nem mascote, e os jogos começam no modo Economia.|Fond fixe, sans effets ni mascotte, et les jeux démarrent en mode Économie.|Ruhiger Hintergrund, keine Effekte oder Maskottchen, Spiele starten im Sparmodus.|Sfondo fermo, senza effetti né mascotte, e i giochi partono in modalità Risparmio.|背景は静止、効果とマスコットなし。ゲームは節約モードで始まります。|배경 고정, 효과와 마스코트 없음, 게임은 절약 모드로 시작합니다.|静态背景，无特效和宠物，游戏以省电模式启动。
Decoración de Navidad|Christmas decoration|Decoração de Natal|Décoration de Noël|Weihnachtsdeko|Decorazioni di Natale|クリスマスの飾り|크리스마스 장식|圣诞装饰
Lucecitas, nieve y gorritos del 1 de diciembre al 6 de enero.|Lights, snow and little hats from December 1 to January 6.|Luzinhas, neve e gorrinhos de 1º de dezembro a 6 de janeiro.|Guirlandes, neige et petits bonnets du 1er décembre au 6 janvier.|Lichter, Schnee und Mützchen vom 1. Dezember bis 6. Januar.|Lucine, neve e cappellini dal 1° dicembre al 6 gennaio.|12月1日から1月6日まで、ライトと雪と帽子。|12월 1일부터 1월 6일까지 전구, 눈, 모자.|12月1日至1月6日显示彩灯、雪花和小帽子。
¡Feliz Navidad!|Merry Christmas!|Feliz Natal!|Joyeux Noël !|Frohe Weihnachten!|Buon Natale!|メリークリスマス！|메리 크리스마스!|圣诞快乐！
¡Feliz Año Nuevo!|Happy New Year!|Feliz Ano Novo!|Bonne année !|Frohes neues Jahr!|Buon anno!|あけましておめでとう！|새해 복 많이 받으세요!|新年快乐！
Decorar en las fiestas|Decorate on holidays|Enfeitar nas festas|Décorer pour les fêtes|An Festen schmücken|Addobbi nelle feste|お祭りの飾り付け|기념일 꾸미기|节日装扮
Luces y adornos en las fiestas mundiales y las de tu país.|Lights and decorations on worldwide holidays and your country's.|Luzes e enfeites nas festas mundiais e nas do seu país.|Lumières et décorations pour les fêtes mondiales et celles de votre pays.|Lichter und Deko zu weltweiten Festen und denen deines Landes.|Luci e addobbi nelle feste mondiali e in quelle del tuo paese.|世界と自分の国の祝日にライトと飾り。|세계 기념일과 내 나라 기념일의 조명과 장식.|全球节日和本国节日的彩灯与装饰。
País de las fiestas|Holiday country|País das festas|Pays des fêtes|Land der Feste|Paese delle feste|お祭りの国|기념일 국가|节日国家
Automático|Automatic|Automático|Automatique|Automatisch|Automatico|自動|자동|自动
Solo mundiales|Worldwide only|Só mundiais|Mondiales seulement|Nur weltweite|Solo mondiali|世界共通のみ|세계 기념일만|仅全球节日
Estados Unidos|United States|Estados Unidos|États-Unis|USA|Stati Uniti|アメリカ|미국|美国
¡Ya casi es Año Nuevo!|New Year is almost here!|O Ano Novo está chegando!|Le Nouvel An approche !|Bald ist Neujahr!|È quasi Capodanno!|もうすぐお正月！|곧 새해예요!|新年快到了！
¡Feliz Día de las Velitas!|Happy Little Candles Day!|Feliz Dia das Velinhas!|Joyeuse fête des bougies !|Frohes Kerzenfest!|Buona festa delle candeline!|ベリータスの日おめでとう！|즐거운 촛불 축제!|蜡烛节快乐！
¡Quien lo vive es quien lo goza!|Those who live it, enjoy it!|Quem vive é quem aproveita!|Qui le vit en profite !|Wer es lebt, genießt es!|Chi lo vive se lo gode!|生きて楽しもう！|즐기는 사람이 임자!|身在其中，乐在其中！
¡Viva Colombia!|Long live Colombia!|Viva a Colômbia!|Vive la Colombie !|Es lebe Kolumbien!|Viva la Colombia!|コロンビア万歳！|콜롬비아 만세!|哥伦比亚万岁！
¡Feliz Amor y Amistad!|Happy Love and Friendship Day!|Feliz Dia do Amor e Amizade!|Joyeuse fête de l'amour et de l'amitié !|Alles Gute zum Tag der Liebe und Freundschaft!|Buona festa dell'amore e dell'amicizia!|愛と友情の日おめでとう！|사랑과 우정의 날을 축하해요!|爱情与友谊节快乐！
¡Feliz San Valentín!|Happy Valentine's Day!|Feliz Dia dos Namorados!|Joyeuse Saint-Valentin !|Frohen Valentinstag!|Buon San Valentino!|ハッピーバレンタイン！|해피 밸런타인데이!|情人节快乐！
¡Feliz Halloween!|Happy Halloween!|Feliz Halloween!|Joyeux Halloween !|Frohes Halloween!|Buon Halloween!|ハッピーハロウィン！|해피 핼러윈!|万圣节快乐！
¡Feliz 4 de julio!|Happy 4th of July!|Feliz 4 de julho!|Joyeux 4 juillet !|Schönen 4. Juli!|Buon 4 luglio!|7月4日おめでとう！|즐거운 7월 4일!|独立日快乐！
¡Feliz Día de Acción de Gracias!|Happy Thanksgiving!|Feliz Dia de Ação de Graças!|Joyeux Thanksgiving !|Frohes Thanksgiving!|Buon Ringraziamento!|ハッピーサンクスギビング！|즐거운 추수감사절!|感恩节快乐！
¡Feliz Carnaval!|Happy Carnival!|Feliz Carnaval!|Joyeux Carnaval !|Schönen Karneval!|Buon Carnevale!|カーニバルを楽しんで！|즐거운 카니발!|狂欢节快乐！
¡Viva Venezuela!|Long live Venezuela!|Viva a Venezuela!|Vive le Venezuela !|Es lebe Venezuela!|Viva il Venezuela!|ベネズエラ万歳！|베네수엘라 만세!|委内瑞拉万岁！
¡Feliz Inti Raymi!|Happy Inti Raymi!|Feliz Inti Raymi!|Joyeux Inti Raymi !|Frohes Inti Raymi!|Buon Inti Raymi!|インティ・ライミおめでとう！|즐거운 인티 라이미!|太阳祭快乐！
¡Felices Fiestas Patrias!|Happy national holidays!|Felizes Festas Pátrias!|Joyeuses fêtes nationales !|Frohe Nationalfeiertage!|Buone feste patrie!|独立記念日おめでとう！|즐거운 독립기념일 연휴!|国庆节快乐！
¡Feliz 25 de Mayo!|Happy May 25!|Feliz 25 de Maio!|Joyeux 25 mai !|Schönen 25. Mai!|Buon 25 maggio!|5月25日おめでとう！|즐거운 5월 25일!|五月二十五日快乐！
¡Feliz Día de la Independencia!|Happy Independence Day!|Feliz Dia da Independência!|Joyeuse fête de l'Indépendance !|Frohen Unabhängigkeitstag!|Buona festa dell'Indipendenza!|独立記念日おめでとう！|즐거운 독립기념일!|独立日快乐！
¡Felices fiestas!|Happy holidays!|Boas festas!|Joyeuses fêtes !|Frohe Festtage!|Buone feste!|楽しい休暇を！|즐거운 연말 되세요!|节日快乐！
Mascota|Pet|Mascote|Mascotte|Maskottchen|Mascotte|マスコット|마스코트|宠物
Pequeña, abajo. Se esconde mientras juegas.|Small, at the bottom. Hides while you play.|Pequena, embaixo. Some enquanto você joga.|Petite, en bas. Elle se cache pendant que vous jouez.|Klein, unten. Versteckt sich beim Spielen.|Piccola, in basso. Si nasconde mentre giochi.|画面下に小さく表示。プレイ中は隠れます。|아래쪽에 작게 표시되고 플레이 중에는 숨습니다.|显示在底部的小宠物，游玩时会隐藏。
Personaje|Character|Personagem|Personnage|Figur|Personaggio|キャラクター|캐릭터|角色
Igual que en el PC|Same as on the PC|Igual ao PC|Comme sur le PC|Wie am PC|Come sul PC|PC と同じにする|PC와 똑같이|与电脑相同
Copia el idioma, el color, el fondo y la mascota de tu PC al conectarse.|Copies the language, color, background and pet from your PC when it connects.|Copia o idioma, a cor, o fundo e o mascote do seu PC ao conectar.|Copie la langue, la couleur, le fond et la mascotte de votre PC à la connexion.|Übernimmt beim Verbinden Sprache, Farbe, Hintergrund und Maskottchen vom PC.|Copia lingua, colore, sfondo e mascotte dal PC quando si connette.|接続時に PC の言語、色、背景、マスコットをコピーします。|연결할 때 PC의 언어, 색, 배경, 마스코트를 복사합니다.|连接时复制电脑的语言、颜色、背景和宠物。
Listo: el teléfono se ve como tu PC|Done: the phone now looks like your PC|Pronto: o celular ficou como o seu PC|C'est fait : le téléphone ressemble à votre PC|Fertig: Das Handy sieht jetzt aus wie dein PC|Fatto: il telefono ora è come il tuo PC|完了：スマホが PC と同じ見た目になりました|완료: 휴대폰이 PC와 같아졌습니다|完成：手机已与电脑一致
Abre tu juego de PSP, PS2 o PS1 y juega aquí mismo.|Open your PSP, PS2 or PS1 game and play right here.|Abra seu jogo de PSP, PS2 ou PS1 e jogue aqui mesmo.|Ouvrez votre jeu PSP, PS2 ou PS1 et jouez ici même.|Öffne dein PSP-, PS2- oder PS1-Spiel und spiele direkt hier.|Apri il tuo gioco PSP, PS2 o PS1 e gioca qui.|PSP・PS2・PS1 のゲームを開いて、ここで遊べます。|PSP, PS2, PS1 게임을 열고 바로 여기서 즐기세요.|打开你的 PSP、PS2 或 PS1 游戏，就在这里玩。
Elegir carpeta de juegos|Choose games folder|Escolher pasta de jogos|Choisir le dossier des jeux|Spieleordner wählen|Scegli la cartella dei giochi|ゲームフォルダーを選ぶ|게임 폴더 선택|选择游戏文件夹
Buscar juegos|Find games|Procurar jogos|Chercher des jeux|Spiele suchen|Cerca giochi|ゲームを検索|게임 찾기|查找游戏
Celular flojo|Weak phone|Celular fraco|Téléphone faible|Schwaches Handy|Telefono debole|非力なスマホ|저사양 폰|低配手机
Equilibrado|Balanced|Equilibrado|Équilibré|Ausgewogen|Bilanciato|バランス|균형|均衡
Bonito|Pretty|Bonito|Joli|Schön|Bello|きれい|예쁘게|画质优先
A mi gusto|My way|Do meu jeito|À mon goût|Nach meinem Geschmack|A modo mio|自分好み|내 마음대로|自定义
Ver todos los ajustes|See all settings|Ver todos os ajustes|Voir tous les réglages|Alle Einstellungen ansehen|Vedi tutte le impostazioni|すべての設定を見る|모든 설정 보기|查看全部设置
Volver a lo recomendado|Back to recommended|Voltar ao recomendado|Revenir aux réglages conseillés|Zurück zur Empfehlung|Torna ai consigliati|おすすめに戻す|권장값으로 되돌리기|恢复推荐设置
Modo liviano|Light mode|Modo leve|Mode léger|Leichtmodus|Modalità leggera|軽量モード|가벼운 모드|轻量模式
Se copiará cuando te conectes al PC|It will copy when you connect to the PC|Será copiado quando você conectar ao PC|La copie se fera à la connexion au PC|Wird beim Verbinden mit dem PC übernommen|Verrà copiato quando ti connetti al PC|PC に接続したときにコピーします|PC에 연결하면 복사됩니다|连接电脑后将会复制
Tu celular|Your phone|Seu celular|Votre téléphone|Dein Handy|Il tuo telefono|あなたのスマホ|내 휴대폰|你的手机
Ver detalles|See details|Ver detalhes|Voir les détails|Details ansehen|Vedi dettagli|詳細を見る|자세히 보기|查看详情
Básico|Basic|Básico|Basique|Einfach|Base|ベーシック|기본형|基础
De entrada|Entry level|De entrada|Entrée de gamme|Einsteiger|Entry level|エントリー|보급형|入门
Gama media|Mid-range|Intermediário|Milieu de gamme|Mittelklasse|Fascia media|ミドルレンジ|중급형|中端
Gama alta|High-end|Avançado|Haut de gamme|Oberklasse|Fascia alta|ハイエンド|고급형|高端
Tope de gama|Flagship|Topo de linha|Très haut de gamme|Spitzenklasse|Top di gamma|フラッグシップ|플래그십|旗舰
Procesador|Processor|Processador|Processeur|Prozessor|Processore|プロセッサ|프로세서|处理器
Gráfica|Graphics|Gráficos|Graphismes|Grafik|Grafica|グラフィック|그래픽|显卡
Es lo que más lo frena|This holds it back the most|É o que mais o limita|C'est ce qui le freine le plus|Das bremst am meisten|È ciò che lo frena di più|いちばんの足かせです|가장 큰 걸림돌이에요|这是最大的短板
No reconocí tu gráfica: el puntaje es aproximado.|I didn't recognize your graphics chip: the score is approximate.|Não reconheci seus gráficos: a pontuação é aproximada.|Puce graphique non reconnue : le score est approximatif.|Grafikchip nicht erkannt: Die Wertung ist ungefähr.|Grafica non riconosciuta: il punteggio è approssimativo.|グラフィックを認識できないため、スコアは目安です。|그래픽을 인식하지 못해 점수는 대략적이에요.|未能识别显卡：分数为估计值。
Qué consolas aguanta|Which consoles it can handle|Quais consoles ele aguenta|Consoles qu'il peut faire tourner|Welche Konsolen es schafft|Quali console regge|対応できるゲーム機|구동 가능한 콘솔|可运行的主机
RPG Maker, novelas y juegos 2D|RPG Maker, visual novels and 2D games|RPG Maker, visual novels e jogos 2D|RPG Maker, visual novels et jeux 2D|RPG Maker, Visual Novels und 2D-Spiele|RPG Maker, visual novel e giochi 2D|RPG Maker・ノベル・2D ゲーム|RPG Maker, 비주얼 노벨, 2D 게임|RPG Maker、视觉小说和 2D 游戏
Muy difícil|Very hard|Muito difícil|Très difficile|Sehr schwer|Molto difficile|かなり厳しい|매우 어려움|很吃力
Velocidad en tus juegos|Speed in your games|Velocidade nos seus jogos|Vitesse dans vos jeux|Tempo in deinen Spielen|Velocità nei tuoi giochi|あなたのゲームでの速度|내 게임 속도|你的游戏运行速度
Algunos juegos|Some games|Alguns jogos|Quelques jeux|Einige Spiele|Alcuni giochi|一部のゲーム|일부 게임|部分游戏
La mayoría|Most games|A maioria|La plupart|Die meisten|La maggior parte|ほとんど|대부분|大多数
De sobra|With room to spare|De sobra|Largement|Locker|Alla grande|余裕あり|여유 있음|绰绰有余
Le falta procesador|Needs a faster processor|Falta processador|Processeur insuffisant|Prozessor zu schwach|Manca processore|プロセッサ性能が不足|프로세서가 부족해요|处理器不足
Le falta gráfica|Needs better graphics|Faltam gráficos|Graphismes insuffisants|Grafik zu schwach|Manca grafica|グラフィック性能が不足|그래픽이 부족해요|显卡不足
Le falta RAM|Needs more RAM|Falta RAM|Pas assez de RAM|Zu wenig RAM|Manca RAM|RAM が不足|RAM이 부족해요|内存不足
Necesita un equipo de 64 bits|Needs a 64-bit device|Precisa de um aparelho de 64 bits|Nécessite un appareil 64 bits|Braucht ein 64-Bit-Gerät|Serve un dispositivo a 64 bit|64 ビット端末が必要|64비트 기기가 필요해요|需要 64 位设备
Lo pesado también lo puedes jugar desde tu PC.|You can also play the heavy stuff from your PC.|Os jogos pesados você também pode jogar pelo PC.|Les jeux lourds se jouent aussi depuis votre PC.|Anspruchsvolles kannst du auch vom PC aus spielen.|I giochi pesanti puoi giocarli anche dal PC.|重いゲームは PC からも遊べます。|무거운 게임은 PC로도 즐길 수 있어요.|大型游戏也可以通过电脑来玩。
Es un cálculo aproximado: cuenta el juego y cuánto se calienta el celular. REX no trae juegos ni BIOS de consolas.|This is an estimate: the game and how hot the phone gets also matter. REX doesn't include games or console BIOS files.|É uma estimativa: o jogo e o aquecimento do celular também contam. O REX não traz jogos nem BIOS de consoles.|C'est une estimation : le jeu et la chauffe du téléphone comptent aussi. REX ne fournit ni jeux ni BIOS de consoles.|Nur eine Schätzung: Spiel und Erwärmung zählen auch. REX enthält keine Spiele und keine Konsolen-BIOS.|È una stima: contano anche il gioco e il surriscaldamento. REX non include giochi né BIOS di console.|これは目安です。ゲームや端末の発熱にも左右されます。REX にはゲームや BIOS は含まれません。|대략적인 계산이에요. 게임과 발열에 따라 달라요. REX에는 게임이나 콘솔 BIOS가 없어요.|此为估算：还取决于游戏和手机发热情况。REX 不附带游戏或主机 BIOS。
Volver a medir|Measure again|Medir de novo|Mesurer à nouveau|Neu messen|Misura di nuovo|再測定|다시 측정|重新检测
FIFA 96 a FIFA 2005|FIFA 96 to FIFA 2005|FIFA 96 a FIFA 2005|de FIFA 96 à FIFA 2005|FIFA 96 bis FIFA 2005|da FIFA 96 a FIFA 2005|FIFA 96～FIFA 2005|FIFA 96~FIFA 2005|FIFA 96 至 FIFA 2005
FIFA 64, 98 y 99|FIFA 64, 98 and 99|FIFA 64, 98 e 99|FIFA 64, 98 et 99|FIFA 64, 98 und 99|FIFA 64, 98 e 99|FIFA 64・98・99|FIFA 64, 98, 99|FIFA 64、98、99
hasta FIFA 14|up to FIFA 14|até FIFA 14|jusqu'à FIFA 14|bis FIFA 14|fino a FIFA 14|FIFA 14 まで|FIFA 14까지|最高 FIFA 14
FIFA 12 a FIFA 15|FIFA 12 to FIFA 15|FIFA 12 a FIFA 15|de FIFA 12 à FIFA 15|FIFA 12 bis FIFA 15|da FIFA 12 a FIFA 15|FIFA 12～FIFA 15|FIFA 12~FIFA 15|FIFA 12 至 FIFA 15
FIFA 2001 a FIFA 14|FIFA 2001 to FIFA 14|FIFA 2001 a FIFA 14|de FIFA 2001 à FIFA 14|FIFA 2001 bis FIFA 14|da FIFA 2001 a FIFA 14|FIFA 2001～FIFA 14|FIFA 2001~FIFA 14|FIFA 2001 至 FIFA 14
FIFA 2002 a FIFA 15|FIFA 2002 to FIFA 15|FIFA 2002 a FIFA 15|de FIFA 2002 à FIFA 15|FIFA 2002 bis FIFA 15|da FIFA 2002 a FIFA 15|FIFA 2002～FIFA 15|FIFA 2002~FIFA 15|FIFA 2002 至 FIFA 15
FIFA Football a FIFA 15|FIFA Football to FIFA 15|FIFA Football a FIFA 15|de FIFA Football à FIFA 15|FIFA Football bis FIFA 15|da FIFA Football a FIFA 15|FIFA Football～FIFA 15|FIFA Football~FIFA 15|FIFA Football 至 FIFA 15
FIFA 08 a FIFA 19|FIFA 08 to FIFA 19|FIFA 08 a FIFA 19|de FIFA 08 à FIFA 19|FIFA 08 bis FIFA 19|da FIFA 08 a FIFA 19|FIFA 08～FIFA 19|FIFA 08~FIFA 19|FIFA 08 至 FIFA 19
GameCube y Wii|GameCube and Wii|GameCube e Wii|GameCube et Wii|GameCube und Wii|GameCube e Wii|GameCube と Wii|GameCube와 Wii|GameCube 和 Wii
Es un juego Unity de Windows|It's a Windows Unity game|É um jogo Unity de Windows|C'est un jeu Unity pour Windows|Das ist ein Unity-Spiel für Windows|È un gioco Unity per Windows|Windows 版の Unity ゲームです|Windows용 Unity 게임입니다|这是 Windows 版 Unity 游戏
Tu celular no da para este juego: le falta memoria RAM. Desde el PC sí lo puedes jugar aquí.|Your phone can't handle this game: not enough RAM. You can still play it here from the PC.|Seu celular não aguenta este jogo: falta memória RAM. Do PC você pode jogá-lo aqui.|Votre téléphone ne peut pas faire tourner ce jeu : pas assez de RAM. Vous pouvez y jouer ici depuis le PC.|Dein Handy schafft dieses Spiel nicht: zu wenig RAM. Vom PC aus kannst du es hier spielen.|Il tuo telefono non regge questo gioco: manca RAM. Puoi giocarci qui dal PC.|このスマホではこのゲームは無理です：RAM が足りません。PC 経由ならここで遊べます。|이 휴대폰으로는 이 게임이 어렵습니다: RAM이 부족합니다. PC를 통하면 여기서 플레이할 수 있습니다.|你的手机带不动这个游戏：内存不足。可以通过电脑在这里游玩。
Tu celular no da para este juego: le falta gráfica. Desde el PC sí lo puedes jugar aquí.|Your phone can't handle this game: the graphics chip is too weak. You can still play it here from the PC.|Seu celular não aguenta este jogo: falta placa gráfica. Do PC você pode jogá-lo aqui.|Votre téléphone ne peut pas faire tourner ce jeu : la puce graphique est trop faible. Vous pouvez y jouer ici depuis le PC.|Dein Handy schafft dieses Spiel nicht: die Grafik ist zu schwach. Vom PC aus kannst du es hier spielen.|Il tuo telefono non regge questo gioco: la grafica è troppo debole. Puoi giocarci qui dal PC.|このスマホではこのゲームは無理です：グラフィック性能が足りません。PC 経由ならここで遊べます。|이 휴대폰으로는 이 게임이 어렵습니다: 그래픽 성능이 부족합니다. PC를 통하면 여기서 플레이할 수 있습니다.|你的手机带不动这个游戏：图形性能不足。可以通过电脑在这里游玩。
Tu celular no da para este juego: le falta un equipo de 64 bits. Desde el PC sí lo puedes jugar aquí.|Your phone can't handle this game: it needs a 64-bit device. You can still play it here from the PC.|Seu celular não aguenta este jogo: precisa de um aparelho de 64 bits. Do PC você pode jogá-lo aqui.|Votre téléphone ne peut pas faire tourner ce jeu : il faut un appareil 64 bits. Vous pouvez y jouer ici depuis le PC.|Dein Handy schafft dieses Spiel nicht: es braucht ein 64-Bit-Gerät. Vom PC aus kannst du es hier spielen.|Il tuo telefono non regge questo gioco: serve un dispositivo a 64 bit. Puoi giocarci qui dal PC.|このスマホではこのゲームは無理です：64 ビット端末が必要です。PC 経由ならここで遊べます。|이 휴대폰으로는 이 게임이 어렵습니다: 64비트 기기가 필요합니다. PC를 통하면 여기서 플레이할 수 있습니다.|你的手机带不动这个游戏：需要 64 位设备。可以通过电脑在这里游玩。
Tu celular debería poder con él.|Your phone should handle it.|Seu celular deve aguentar.|Votre téléphone devrait y arriver.|Dein Handy sollte das schaffen.|Il tuo telefono dovrebbe farcela.|このスマホなら動くはずです。|이 휴대폰이라면 될 것입니다.|你的手机应该带得动。
Va justo: puede abrir, pero lento o con fallos.|It's borderline: it may open, but slowly or with glitches.|Vai no limite: pode abrir, mas lento ou com falhas.|C'est juste : il peut s'ouvrir, mais lentement ou avec des bugs.|Es wird knapp: es startet vielleicht, aber langsam oder mit Fehlern.|È al limite: può aprirsi, ma lento o con errori.|ぎりぎりです：起動しても遅いか不具合が出るかもしれません。|아슬아슬합니다: 실행돼도 느리거나 오류가 있을 수 있습니다.|比较勉强：可能能打开，但会卡顿或出错。
Intentarlo igual|Try anyway|Tentar mesmo assim|Essayer quand même|Trotzdem versuchen|Prova comunque|それでも試す|그래도 시도|仍要尝试
Prepararlo en este celular|Set it up on this phone|Preparar neste celular|Le préparer sur ce téléphone|Auf diesem Handy einrichten|Preparalo su questo telefono|このスマホで準備する|이 휴대폰에 준비|在这部手机上准备
Jugarlo desde el PC con Moonlight|Play it from the PC with Moonlight|Jogar do PC com Moonlight|Y jouer depuis le PC avec Moonlight|Vom PC mit Moonlight spielen|Giocalo dal PC con Moonlight|Moonlight で PC から遊ぶ|Moonlight로 PC에서 플레이|用 Moonlight 从电脑游玩
Jugarlo desde el PC|Play it from the PC|Jogar do PC|Y jouer depuis le PC|Vom PC spielen|Giocalo dal PC|PC から遊ぶ|PC에서 플레이|从电脑游玩
No hay espacio para prepararlo aquí|There is no room to set it up here|Não há espaço para preparar aqui|Pas assez de place pour le préparer ici|Kein Platz, um es hier einzurichten|Non c'è spazio per prepararlo qui|ここで準備する空き容量がありません|여기에 준비할 공간이 없습니다|这里没有足够空间准备
Si el juego tiene versión para Android (.apk) o para navegador, esa es la más estable: agrégala y no necesitas nada más.|If the game has an Android (.apk) or browser version, that one is the most stable: add it and you need nothing else.|Se o jogo tiver versão para Android (.apk) ou navegador, essa é a mais estável: adicione e não precisa de mais nada.|Si le jeu a une version Android (.apk) ou navigateur, c'est la plus stable : ajoutez-la, rien d'autre n'est nécessaire.|Gibt es eine Android- (.apk) oder Browserversion, ist sie am stabilsten: füge sie hinzu, mehr brauchst du nicht.|Se il gioco ha una versione Android (.apk) o browser, è la più stabile: aggiungila e non serve altro.|Android（.apk）版かブラウザ版があれば、それが一番安定です：追加するだけで OK。|Android(.apk)나 브라우저 버전이 있으면 그것이 가장 안정적입니다: 추가하면 끝입니다.|如果游戏有安卓版（.apk）或网页版，那个最稳定：添加即可，无需其他。
Un permiso para que se abra solo|A permission so it opens by itself|Uma permissão para abrir sozinho|Une autorisation pour qu'il s'ouvre seul|Eine Berechtigung, damit es von selbst startet|Un permesso perché si apra da solo|自動で開くための権限|자동 실행을 위한 권한|让游戏自动打开的权限
Con acceso a los archivos, REX deja el juego dentro de GameNative y se abre con un toque. Sin él, lo agregas tú a mano la primera vez.|With file access, REX puts the game inside GameNative and it opens with one tap. Without it, you add it by hand the first time.|Com acesso aos arquivos, o REX deixa o jogo dentro do GameNative e ele abre com um toque. Sem isso, você o adiciona à mão na primeira vez.|Avec l'accès aux fichiers, REX place le jeu dans GameNative et il s'ouvre d'un toucher. Sans lui, vous l'ajoutez à la main la première fois.|Mit Dateizugriff legt REX das Spiel in GameNative ab und es startet mit einem Tipp. Ohne ihn fügst du es beim ersten Mal selbst hinzu.|Con l'accesso ai file, REX mette il gioco dentro GameNative e si apre con un tocco. Senza, lo aggiungi a mano la prima volta.|ファイルアクセスを許可すると、REX がゲームを GameNative に入れ、ワンタップで開けます。なければ初回は手動で追加します。|파일 접근을 허용하면 REX가 게임을 GameNative에 넣어 한 번의 터치로 열립니다. 없으면 처음에 직접 추가해야 합니다.|授予文件访问权限后，REX 会把游戏放进 GameNative，一点即开。否则第一次需手动添加。
Dar el permiso|Grant permission|Dar a permissão|Autoriser|Erlauben|Concedi il permesso|権限を許可|권한 허용|授予权限
Seguir sin permiso|Continue without it|Continuar sem permissão|Continuer sans|Ohne fortfahren|Continua senza|許可せず続ける|권한 없이 계속|不授权继续
Instalar GameNative (app aparte, gratis y libre)|Install GameNative (separate app, free and open source)|Instalar o GameNative (app separado, grátis e livre)|Installer GameNative (appli à part, gratuite et libre)|GameNative installieren (eigene App, kostenlos und frei)|Installa GameNative (app a parte, gratis e libera)|GameNative をインストール（別アプリ・無料のオープンソース）|GameNative 설치 (별도 앱, 무료 오픈소스)|安装 GameNative（独立应用，免费开源）
Darle a GameNative acceso a los archivos|Give GameNative access to files|Dar ao GameNative acesso aos arquivos|Donner à GameNative l'accès aux fichiers|GameNative Dateizugriff geben|Dai a GameNative l'accesso ai file|GameNative にファイルアクセスを許可|GameNative에 파일 접근 허용|授予 GameNative 文件访问权限
Bajar GameNative|Download GameNative|Baixar GameNative|Télécharger GameNative|GameNative herunterladen|Scarica GameNative|GameNative をダウンロード|GameNative 다운로드|下载 GameNative
Ya lo tiene: abrir|It already has it: open|Já tem: abrir|Il l’a déjà : ouvrir|Hat es schon: öffnen|Ce l’ha già: apri|許可済み：開く|이미 있음: 열기|已有权限：打开
Dar permiso a GameNative|Grant GameNative permission|Dar permissão ao GameNative|Autoriser GameNative|GameNative erlauben|Dai il permesso a GameNative|GameNative に権限を許可|GameNative 권한 허용|授权 GameNative
Falta:|Still needed:|Falta:|Il manque :|Es fehlt noch:|Manca:|残りの手順：|남은 단계:|还需要：
Todo listo.|All set.|Tudo pronto.|Tout est prêt.|Alles bereit.|Tutto pronto.|準備完了。|준비 완료.|一切就绪。
La primera vez tarda: GameNative baja sus piezas y copia el juego a su memoria.|The first time takes a while: GameNative downloads its parts and copies the game into its storage.|A primeira vez demora: o GameNative baixa suas peças e copia o jogo para a memória dele.|La première fois est longue : GameNative télécharge ses composants et copie le jeu chez lui.|Beim ersten Mal dauert es: GameNative lädt seine Teile und kopiert das Spiel in seinen Speicher.|La prima volta ci vuole un po': GameNative scarica i suoi componenti e copia il gioco nella sua memoria.|初回は時間がかかります：GameNative が部品をダウンロードし、ゲームをコピーします。|처음에는 시간이 걸립니다: GameNative가 구성 요소를 내려받고 게임을 복사합니다.|第一次较慢：GameNative 会下载组件并把游戏复制到它的存储中。
Este juego trae varios .exe: si GameNative pregunta, elige|This game has several .exe files: if GameNative asks, choose|Este jogo tem vários .exe: se o GameNative perguntar, escolha|Ce jeu contient plusieurs .exe : si GameNative demande, choisissez|Dieses Spiel hat mehrere .exe: falls GameNative fragt, wähle|Questo gioco ha più .exe: se GameNative chiede, scegli|このゲームには .exe が複数あります：GameNative に聞かれたら次を選択|.exe 파일이 여러 개입니다: GameNative가 물으면 선택하세요|此游戏有多个 .exe：如果 GameNative 询问，请选择
Abrir igual|Open anyway|Abrir mesmo assim|Ouvrir quand même|Trotzdem öffnen|Apri comunque|それでも開く|그래도 열기|仍然打开
No pude abrir el juego|I couldn't open the game|Não consegui abrir o jogo|Impossible d'ouvrir le jeu|Das Spiel ließ sich nicht öffnen|Impossibile aprire il gioco|ゲームを開けませんでした|게임을 열 수 없습니다|无法打开游戏
Agrégalo una vez en GameNative|Add it once in GameNative|Adicione uma vez no GameNative|Ajoutez-le une fois dans GameNative|Einmal in GameNative hinzufügen|Aggiungilo una volta in GameNative|GameNative に一度だけ追加|GameNative에 한 번만 추가|在 GameNative 中添加一次
1. En GameNative toca Skip login y luego ＋.|1. In GameNative tap Skip login, then ＋.|1. No GameNative toque em Skip login e depois em ＋.|1. Dans GameNative, touchez Skip login puis ＋.|1. Tippe in GameNative auf Skip login und dann auf ＋.|1. In GameNative tocca Skip login e poi ＋.|1. GameNative で Skip login をタップし、次に ＋。|1. GameNative에서 Skip login을 누른 뒤 ＋.|1. 在 GameNative 中点 Skip login，然后点 ＋。
2. Elige la carpeta:|2. Choose the folder:|2. Escolha a pasta:|2. Choisissez le dossier :|2. Wähle den Ordner:|2. Scegli la cartella:|2. フォルダーを選択：|2. 폴더 선택:|2. 选择文件夹：
3. Vuelve a REX.|3. Come back to REX.|3. Volte ao REX.|3. Revenez à REX.|3. Kehre zu REX zurück.|3. Torna a REX.|3. REX に戻る。|3. REX로 돌아오세요.|3. 返回 REX。
Abrir GameNative|Open GameNative|Abrir GameNative|Ouvrir GameNative|GameNative öffnen|Apri GameNative|GameNative を開く|GameNative 열기|打开 GameNative
Ya lo agregué|I added it|Já adicionei|Je l'ai ajouté|Schon hinzugefügt|L'ho aggiunto|追加しました|추가했어요|我已添加
Dar el permiso y que se haga solo|Grant permission and let it happen by itself|Dar a permissão e deixar automático|Autoriser et laisser faire tout seul|Erlauben und automatisch erledigen lassen|Concedi il permesso e fai da sé|権限を許可して自動にする|권한을 주고 자동으로 하기|授权并自动完成
Más ligero (menos resolución)|Lighter (lower resolution)|Mais leve (menos resolução)|Plus léger (résolution réduite)|Leichter (weniger Auflösung)|Più leggero (meno risoluzione)|軽量（低解像度）|가볍게 (낮은 해상도)|更流畅（降低分辨率）
Más estable (si se cierra o sale negro)|More stable (if it closes or goes black)|Mais estável (se fechar ou ficar preto)|Plus stable (s'il se ferme ou reste noir)|Stabiler (bei Absturz oder schwarzem Bild)|Più stabile (se si chiude o resta nero)|安定重視（落ちる・黒画面のとき）|안정적으로 (꺼지거나 검은 화면일 때)|更稳定（闪退或黑屏时）
Ayuda con este juego|Help with this game|Ajuda com este jogo|Aide pour ce jeu|Hilfe zu diesem Spiel|Aiuto con questo gioco|このゲームのヘルプ|이 게임 도움말|此游戏的帮助
1. Prueba «Más estable».|1. Try “More stable”.|1. Tente «Mais estável».|1. Essayez « Plus stable ».|1. Probiere „Stabiler“.|1. Prova «Più stabile».|1. 「安定重視」を試す。|1. 「안정적으로」를 켜 보세요.|1. 试试“更稳定”。
2. En GameNative, abre los ajustes del juego y pon FEXCore o Box64 en «Stability».|2. In GameNative, open the game's settings and set FEXCore or Box64 to “Stability”.|2. No GameNative, abra os ajustes do jogo e ponha FEXCore ou Box64 em «Stability».|2. Dans GameNative, ouvrez les réglages du jeu et mettez FEXCore ou Box64 sur « Stability ».|2. Öffne in GameNative die Spieleinstellungen und stelle FEXCore oder Box64 auf „Stability“.|2. In GameNative apri le impostazioni del gioco e metti FEXCore o Box64 su «Stability».|2. GameNative のゲーム設定で FEXCore か Box64 を「Stability」にする。|2. GameNative의 게임 설정에서 FEXCore나 Box64를 「Stability」로 바꾸세요.|2. 在 GameNative 的游戏设置中，把 FEXCore 或 Box64 设为“Stability”。
3. Si nada funciona, juégalo desde el PC.|3. If nothing works, play it from the PC.|3. Se nada funcionar, jogue pelo PC.|3. Si rien ne marche, jouez depuis le PC.|3. Wenn nichts hilft, spiele es vom PC aus.|3. Se nulla funziona, giocalo dal PC.|3. どれもだめなら PC から遊ぶ。|3. 그래도 안 되면 PC에서 플레이하세요.|3. 都不行就从电脑游玩。
Las partidas quedan dentro de GameNative: REX no las puede leer ni ponerles trucos.|Saves stay inside GameNative: REX can't read them or add cheats.|Os saves ficam dentro do GameNative: o REX não consegue lê-los nem usar truques.|Les sauvegardes restent dans GameNative : REX ne peut ni les lire ni y ajouter des triches.|Spielstände bleiben in GameNative: REX kann sie weder lesen noch cheaten.|I salvataggi restano dentro GameNative: REX non può leggerli né usarvi trucchi.|セーブは GameNative 内に残ります：REX は読み取りもチートもできません。|세이브는 GameNative 안에 있어 REX가 읽거나 치트를 쓸 수 없습니다.|存档保存在 GameNative 内：REX 无法读取或使用作弊。
Preparando el juego… (los grandes tardan varios minutos)|Setting up the game… (big ones take several minutes)|Preparando o jogo… (os grandes levam vários minutos)|Préparation du jeu… (les gros prennent plusieurs minutes)|Spiel wird vorbereitet… (große brauchen einige Minuten)|Preparazione del gioco… (quelli grandi richiedono minuti)|ゲームを準備中…（大きいものは数分かかります）|게임 준비 중… (큰 게임은 몇 분 걸립니다)|正在准备游戏…（大型游戏需几分钟）
Logros|Achievements|Conquistas|Succès|Erfolge|Obiettivi|実績|업적|成就
Ver logros|See achievements|Ver conquistas|Voir les succès|Erfolge ansehen|Vedi obiettivi|実績を見る|업적 보기|查看成就
Logro:|Achievement:|Conquista:|Succès :|Erfolg:|Obiettivo:|実績：|업적:|成就：
Te falta poco:|Almost there:|Falta pouco:|Presque :|Fast geschafft:|Ci sei quasi:|あと少し：|거의 다 왔어요:|快达成了：
Empieza con:|Start with:|Comece com:|Commence par :|Beginne mit:|Inizia con:|まずはこれ：|먼저 도전:|从这个开始：
¡Los tienes todos!|You have them all!|Você tem todas!|Vous les avez tous !|Du hast alle!|Li hai tutti!|すべて達成！|모두 달성했어요!|全部达成！
{0} de {1}|{0} of {1}|{0} de {1}|{0} sur {1}|{0} von {1}|{0} di {1}|{0} / {1}|{0} / {1}|{0} / {1}
{0} de {1} min|{0} of {1} min|{0} de {1} min|{0} sur {1} min|{0} von {1} Min.|{0} di {1} min|{0} / {1} 分|{0} / {1}분|{0} / {1} 分钟
{0} de {1} h|{0} of {1} h|{0} de {1} h|{0} sur {1} h|{0} von {1} Std.|{0} di {1} h|{0} / {1} 時間|{0} / {1}시간|{0} / {1} 小时
{0} logros nuevos|{0} new achievements|{0} conquistas novas|{0} nouveaux succès|{0} neue Erfolge|{0} nuovi obiettivi|新しい実績 {0} 件|새 업적 {0}개|{0} 个新成就
Lo que juegas en apps aparte (PPSSPP, ARMSX, GameNative o Moonlight) no se puede contar.|Play in separate apps (PPSSPP, ARMSX, GameNative or Moonlight) can't be counted.|O que você joga em outros apps (PPSSPP, ARMSX, GameNative ou Moonlight) não dá para contar.|Le jeu dans des applis à part (PPSSPP, ARMSX, GameNative ou Moonlight) ne peut pas être compté.|Spielzeit in separaten Apps (PPSSPP, ARMSX, GameNative oder Moonlight) lässt sich nicht zählen.|Il gioco in app separate (PPSSPP, ARMSX, GameNative o Moonlight) non si può contare.|別アプリ（PPSSPP、ARMSX、GameNative、Moonlight）でのプレイは数えられません。|별도 앱(PPSSPP, ARMSX, GameNative, Moonlight)에서 한 플레이는 셀 수 없어요.|在其他应用（PPSSPP、ARMSX、GameNative 或 Moonlight）中游玩无法计入。
Primera partida|First game|Primeira partida|Première partie|Erstes Spiel|Prima partita|はじめてのプレイ|첫 플레이|初次游玩
Juega 5 minutos|Play for 5 minutes|Jogue 5 minutos|Jouez 5 minutes|Spiele 5 Minuten|Gioca 5 minuti|5 分プレイする|5분 플레이하기|游玩 5 分钟
Clásico de PS1|PS1 classic|Clássico do PS1|Classique PS1|PS1-Klassiker|Classico PS1|PS1 の名作|PS1 클래식|PS1 经典
Juega 10 minutos en PS1|Play PS1 for 10 minutes|Jogue 10 minutos no PS1|Jouez 10 minutes sur PS1|Spiele 10 Minuten PS1|Gioca 10 minuti su PS1|PS1 を 10 分プレイする|PS1을 10분 플레이하기|玩 PS1 游戏 10 分钟
De bolsillo|Pocket sized|De bolso|De poche|Für die Tasche|Tascabile|ポケットサイズ|주머니 속|掌上时光
Juega 10 minutos en PSP|Play PSP for 10 minutes|Jogue 10 minutos no PSP|Jouez 10 minutes sur PSP|Spiele 10 Minuten PSP|Gioca 10 minuti su PSP|PSP を 10 分プレイする|PSP를 10분 플레이하기|玩 PSP 游戏 10 分钟
Leyenda de PS2|PS2 legend|Lenda do PS2|Légende de la PS2|PS2-Legende|Leggenda PS2|PS2 の伝説|PS2 전설|PS2 传奇
Juega 10 minutos en PS2|Play PS2 for 10 minutes|Jogue 10 minutos no PS2|Jouez 10 minutes sur PS2|Spiele 10 Minuten PS2|Gioca 10 minuti su PS2|PS2 を 10 分プレイする|PS2를 10분 플레이하기|玩 PS2 游戏 10 分钟
Trotamundos|Globetrotter|Viajante|Globe-trotter|Weltenbummler|Giramondo|世界旅行者|세계 여행자|环游世界
Juega en PS1, PSP y PS2 (10 minutos en cada una)|Play PS1, PSP and PS2 (10 minutes each)|Jogue PS1, PSP e PS2 (10 minutos em cada)|Jouez sur PS1, PSP et PS2 (10 minutes chacune)|Spiele PS1, PSP und PS2 (je 10 Minuten)|Gioca a PS1, PSP e PS2 (10 minuti ciascuna)|PS1・PSP・PS2 を各 10 分プレイする|PS1, PSP, PS2를 각각 10분 플레이하기|分别玩 PS1、PSP 和 PS2 各 10 分钟
Aventurero|Adventurer|Aventureiro|Aventurier|Abenteurer|Avventuriero|冒険者|모험가|冒险家
Juega 30 minutos a un juego del teléfono|Play a phone game for 30 minutes|Jogue 30 minutos um jogo do celular|Jouez 30 minutes à un jeu du téléphone|Spiele 30 Minuten ein Handyspiel|Gioca 30 minuti a un gioco del telefono|スマホ内のゲームを 30 分プレイする|휴대폰 게임을 30분 플레이하기|玩手机内的游戏 30 分钟
Calentando|Warming up|Aquecendo|Échauffement|Aufwärmen|Riscaldamento|ウォームアップ|몸풀기|热身
Juega 1 hora en total|Play 1 hour in total|Jogue 1 hora no total|Jouez 1 heure au total|Spiele insgesamt 1 Stunde|Gioca 1 ora in totale|合計 1 時間プレイする|총 1시간 플레이하기|累计游玩 1 小时
Enganchado|Hooked|Viciado|Accro|Gefesselt|Preso dal gioco|夢中|푹 빠짐|欲罢不能
Juega 10 horas en total|Play 10 hours in total|Jogue 10 horas no total|Jouez 10 heures au total|Spiele insgesamt 10 Stunden|Gioca 10 ore in totale|合計 10 時間プレイする|총 10시간 플레이하기|累计游玩 10 小时
Leyenda del sofá|Couch legend|Lenda do sofá|Légende du canapé|Sofa-Legende|Leggenda del divano|ソファの伝説|소파의 전설|沙发传奇
Juega 50 horas en total|Play 50 hours in total|Jogue 50 horas no total|Jouez 50 heures au total|Spiele insgesamt 50 Stunden|Gioca 50 ore in totale|合計 50 時間プレイする|총 50시간 플레이하기|累计游玩 50 小时
Fiel|Loyal|Fiel|Fidèle|Treu|Fedele|一途|일편단심|专一
Juega 5 horas al mismo juego|Play the same game for 5 hours|Jogue 5 horas o mesmo jogo|Jouez 5 heures au même jeu|Spiele 5 Stunden dasselbe Spiel|Gioca 5 ore allo stesso gioco|同じゲームを 5 時間プレイする|같은 게임을 5시간 플레이하기|同一款游戏玩 5 小时
Coleccionista|Collector|Colecionador|Collectionneur|Sammler|Collezionista|コレクター|수집가|收藏家
Juega a 5 juegos distintos|Play 5 different games|Jogue 5 jogos diferentes|Jouez à 5 jeux différents|Spiele 5 verschiedene Spiele|Gioca a 5 giochi diversi|5 本の違うゲームをプレイする|서로 다른 게임 5개 플레이하기|玩 5 款不同的游戏
Museo andante|Walking museum|Museu ambulante|Musée ambulant|Wandelndes Museum|Museo ambulante|歩く博物館|걸어 다니는 박물관|移动博物馆
Juega a 15 juegos distintos|Play 15 different games|Jogue 15 jogos diferentes|Jouez à 15 jeux différents|Spiele 15 verschiedene Spiele|Gioca a 15 giochi diversi|15 本の違うゲームをプレイする|서로 다른 게임 15개 플레이하기|玩 15 款不同的游戏
Pitazo inicial|Kick-off|Apito inicial|Coup d'envoi|Anpfiff|Fischio d'inizio|キックオフ|킥오프|开球
Juega 1 hora de fútbol|Play football games for 1 hour|Jogue 1 hora de futebol|Jouez 1 heure de football|Spiele 1 Stunde Fußball|Gioca 1 ora a calcio|サッカーゲームを 1 時間プレイする|축구 게임을 1시간 플레이하기|玩足球游戏 1 小时
Campeón|Champion|Campeão|Champion|Meister|Campione|チャンピオン|챔피언|冠军
Juega 10 horas de fútbol|Play football games for 10 hours|Jogue 10 horas de futebol|Jouez 10 heures de football|Spiele 10 Stunden Fußball|Gioca 10 ore a calcio|サッカーゲームを 10 時間プレイする|축구 게임을 10시간 플레이하기|玩足球游戏 10 小时
Guerrero|Warrior|Guerreiro|Guerrier|Krieger|Guerriero|戦士|전사|战士
Juega 1 hora de juegos de pelea|Play fighting games for 1 hour|Jogue 1 hora de jogos de luta|Jouez 1 heure à des jeux de combat|Spiele 1 Stunde Kampfspiele|Gioca 1 ora a picchiaduro|格闘ゲームを 1 時間プレイする|격투 게임을 1시간 플레이하기|玩格斗游戏 1 小时
A salvo|Safe and sound|A salvo|En sécurité|In Sicherheit|Al sicuro|セーブ完了|안전하게 저장|安然无恙
Guarda una partida dentro de un juego de consola|Save inside a console game|Salve dentro de um jogo de console|Sauvegardez dans un jeu de console|Speichere in einem Konsolenspiel|Salva dentro un gioco per console|コンソールゲーム内でセーブする|콘솔 게임 안에서 저장하기|在主机游戏中存一次档
Tramposo con estilo|Stylish cheater|Trapaceiro estiloso|Tricheur avec style|Schummeln mit Stil|Baro con stile|華麗なるチーター|멋진 치터|优雅的作弊者
Usa un truco|Use a cheat|Use um truque|Utilisez une triche|Nutze einen Cheat|Usa un trucco|チートを使う|치트 사용하기|使用一次作弊
En tu idioma|In your language|No seu idioma|Dans votre langue|In deiner Sprache|Nella tua lingua|あなたの言葉で|내 언어로|用你的语言
Pon una traducción en un juego|Put a translation into a game|Coloque uma tradução em um jogo|Mettez une traduction dans un jeu|Setze eine Übersetzung in ein Spiel ein|Metti una traduzione in un gioco|ゲームに翻訳を適用する|게임에 번역 적용하기|给游戏应用翻译
Constante|Consistent|Constante|Assidu|Beständig|Costante|継続は力|꾸준함|持之以恒
Juega 7 días distintos seguidos (5 minutos al día)|Play 7 days in a row (5 minutes a day)|Jogue 7 dias seguidos (5 minutos por dia)|Jouez 7 jours d'affilée (5 minutes par jour)|Spiele 7 Tage in Folge (5 Minuten am Tag)|Gioca 7 giorni di fila (5 minuti al giorno)|7 日連続でプレイする（1 日 5 分）|7일 연속 플레이하기(하루 5분)|连续 7 天游玩（每天 5 分钟）
Trasnochador|Night owl|Coruja|Couche-tard|Nachteule|Nottambulo|夜ふかし|올빼미|夜猫子
Juega 10 minutos entre las 12 y las 5 de la mañana|Play 10 minutes between midnight and 5 a.m.|Jogue 10 minutos entre a meia-noite e as 5 da manhã|Jouez 10 minutes entre minuit et 5 h du matin|Spiele 10 Minuten zwischen 0 und 5 Uhr|Gioca 10 minuti tra mezzanotte e le 5|午前 0 時から 5 時の間に 10 分プレイする|자정부터 새벽 5시 사이에 10분 플레이하기|在凌晨 0 点到 5 点之间游玩 10 分钟
Motor|Engine|Motor|Moteur|Engine|Motore|エンジン|엔진|引擎
Peso|Size|Tamanho|Taille|Größe|Dimensione|サイズ|크기|大小
Última vez|Last played|Última vez|Dernière fois|Zuletzt gespielt|Ultima volta|最後のプレイ|마지막 플레이|上次游玩
Agregado|Added|Adicionado|Ajouté|Hinzugefügt|Aggiunto|追加日|추가한 날|添加时间
Consola|Console|Console|Console|Konsole|Console|ゲーム機|콘솔|主机
Serie|Serial|Série|Série|Seriennummer|Seriale|型番|시리얼|编号
Leer más|Read more|Ler mais|Lire la suite|Mehr lesen|Leggi tutto|もっと読む|더 보기|展开
Leer menos|Show less|Ler menos|Réduire|Weniger|Mostra meno|閉じる|접기|收起
Escrita por ti|Written by you|Escrita por você|Écrit par vous|Von dir geschrieben|Scritta da te|自分で書いた説明|직접 작성|由你撰写
De Wikipedia|From Wikipedia|Da Wikipédia|De Wikipédia|Aus Wikipedia|Da Wikipedia|Wikipedia より|위키백과 출처|来自维基百科
De Steam|From Steam|Da Steam|De Steam|Aus Steam|Da Steam|Steam より|Steam 출처|来自 Steam
De VNDB|From VNDB|Do VNDB|De VNDB|Aus VNDB|Da VNDB|VNDB より|VNDB 출처|来自 VNDB
Traducida|Translated|Traduzida|Traduite|Übersetzt|Tradotta|翻訳済み|번역됨|已翻译
Traduciendo…|Translating…|Traduzindo…|Traduction…|Wird übersetzt…|Traduzione…|翻訳中…|번역 중…|正在翻译…
Para traducirla, une REX a tu PC o pega tu clave en 🌐 Traducir de un juego RPG.|To translate it, connect REX to your PC or paste your key in 🌐 Translate on an RPG game.|Para traduzi-la, conecte o REX ao seu PC ou cole sua chave em 🌐 Traduzir de um jogo RPG.|Pour la traduire, connectez REX à votre PC ou collez votre clé dans 🌐 Traduire d'un jeu RPG.|Zum Übersetzen verbinde REX mit deinem PC oder füge deinen Schlüssel unter 🌐 Übersetzen bei einem RPG ein.|Per tradurla, collega REX al PC o incolla la tua chiave in 🌐 Traduci di un gioco RPG.|翻訳するには REX を PC に接続するか、RPG の「🌐 翻訳」にキーを貼り付けてください。|번역하려면 REX를 PC에 연결하거나 RPG 게임의 🌐 번역에 키를 붙여 넣으세요.|要翻译，请将 REX 连接到电脑，或在 RPG 游戏的 🌐 翻译中粘贴密钥。
Del propio juego|From the game itself|Do próprio jogo|Du jeu lui-même|Aus dem Spiel|Dal gioco stesso|ゲーム内の説明|게임 자체 설명|来自游戏本身
🔎 Buscar sinopsis en internet|🔎 Search for a synopsis online|🔎 Buscar sinopse na internet|🔎 Chercher un synopsis en ligne|🔎 Beschreibung online suchen|🔎 Cerca la trama online|🔎 あらすじをネットで検索|🔎 인터넷에서 줄거리 찾기|🔎 联网查找简介
REX manda solo el nombre del juego a Steam, Wikipedia o VNDB.|REX sends only the game's name to Steam, Wikipedia or VNDB.|O REX envia apenas o nome do jogo ao Steam, Wikipédia ou VNDB.|REX envoie seulement le nom du jeu à Steam, Wikipédia ou VNDB.|REX sendet nur den Spielnamen an Steam, Wikipedia oder VNDB.|REX invia solo il nome del gioco a Steam, Wikipedia o VNDB.|REX が Steam・Wikipedia・VNDB に送るのはゲーム名だけです。|REX는 게임 이름만 Steam, 위키백과, VNDB에 보냅니다.|REX 只把游戏名称发送给 Steam、维基百科或 VNDB。
Buscando sinopsis…|Searching for a synopsis…|Buscando sinopse…|Recherche du synopsis…|Beschreibung wird gesucht…|Cerco la trama…|あらすじを検索中…|줄거리 찾는 중…|正在查找简介…
No encontré la sinopsis de este juego.|I couldn't find a synopsis for this game.|Não encontrei a sinopse deste jogo.|Aucun synopsis trouvé pour ce jeu.|Keine Beschreibung für dieses Spiel gefunden.|Non ho trovato la trama di questo gioco.|このゲームのあらすじは見つかりませんでした。|이 게임의 줄거리를 찾지 못했습니다.|没有找到这个游戏的简介。
✏️ Escribirla|✏️ Write it|✏️ Escrever|✏️ L'écrire|✏️ Selbst schreiben|✏️ Scrivila|✏️ 自分で書く|✏️ 직접 쓰기|✏️ 自己撰写
Buscar otra vez|Search again|Buscar de novo|Chercher à nouveau|Erneut suchen|Cerca di nuovo|もう一度検索|다시 찾기|重新查找
No pude buscar. Revisa tu internet.|I couldn't search. Check your internet.|Não consegui buscar. Verifique a internet.|Recherche impossible. Vérifiez votre connexion.|Suche fehlgeschlagen. Prüfe dein Internet.|Ricerca non riuscita. Controlla internet.|検索できませんでした。ネット接続を確認してください。|검색하지 못했습니다. 인터넷을 확인하세요.|无法查找，请检查网络。
Guardar|Save|Salvar|Enregistrer|Speichern|Salva|保存|저장|保存
Ver la imagen completa|See the full image|Ver a imagem completa|Voir l'image entière|Ganzes Bild ansehen|Vedi l'immagine intera|画像全体を見る|전체 이미지 보기|查看完整图片
Ampliar o ajustar|Zoom in or fit|Ampliar ou ajustar|Agrandir ou ajuster|Vergrößern oder anpassen|Ingrandisci o adatta|拡大／全体表示|확대 또는 맞춤|放大或适应屏幕
Fondo borroso en la ficha|Blurred background on the game page|Fundo desfocado na ficha|Fond flou sur la fiche|Unscharfer Hintergrund auf der Spielseite|Sfondo sfocato nella scheda|ゲーム情報の背景をぼかす|게임 정보 배경 흐리게|游戏详情背景模糊
Difumina la imagen de arriba al abrir un juego. Apagado se ve nítida.|Blurs the picture at the top when you open a game. When off, it looks sharp.|Desfoca a imagem de cima ao abrir um jogo. Desligado, fica nítida.|Floute l'image du haut quand tu ouvres un jeu. Désactivé, elle reste nette.|Zeichnet das Bild oben beim Öffnen eines Spiels weich. Aus: Es bleibt scharf.|Sfoca l'immagine in alto quando apri un gioco. Se disattivato, resta nitida.|ゲームを開いたとき上の画像をぼかします。オフなら鮮明に表示されます。|게임을 열 때 위쪽 이미지를 흐리게 합니다. 끄면 선명하게 보입니다.|打开游戏时模糊顶部图片。关闭时清晰显示。
Fondo|Background|Fundo|Fond|Hintergrund|Sfondo|背景|배경|背景
Regalo de lanzamiento|Launch gift|Presente de lançamento|Cadeau de lancement|Geschenk zum Start|Regalo di lancio|ローンチ記念ギフト|출시 기념 선물|发布礼物
Llegaste al despegue de REX|You made it to REX's liftoff|Você chegou à decolagem do REX|Tu es là pour le décollage de REX|Du bist beim Start von REX dabei|Sei arrivato al decollo di REX|REXの打ち上げへようこそ|REX의 이륙에 함께하셨어요|你赶上了 REX 的起飞
Gracias por estar desde el comienzo. Esta caja trae seis cosas para decorar tu REX, y solo se regala durante el lanzamiento.|Thanks for being here from the start. This box has six things to decorate your REX, and it is only given away during the launch.|Obrigado por estar aqui desde o começo. Esta caixa traz seis coisas para decorar seu REX e só é dada durante o lançamento.|Merci d'être là depuis le début. Cette boîte contient six choses pour décorer ton REX et n'est offerte que pendant le lancement.|Danke, dass du von Anfang an dabei bist. Diese Box enthält sechs Dinge zum Dekorieren deines REX und wird nur zum Start verschenkt.|Grazie per esserci fin dall'inizio. Questa scatola contiene sei cose per decorare il tuo REX e si regala solo durante il lancio.|最初から来てくれてありがとう。この箱にはREXを飾る6つのアイテムが入っていて、ローンチ期間中だけもらえます。|처음부터 함께해 주셔서 고마워요. 이 상자에는 REX를 꾸미는 여섯 가지가 들어 있고, 출시 기간에만 드려요.|感谢你从一开始就在。这个盒子里有六样装扮 REX 的东西，只在发布期间赠送。
Aquí estrenas el fondo y los colores. Lo demás te espera en la Casita de tu PC.|Here you get the background and the colors. The rest is waiting in the Casita on your PC.|Aqui você estreia o fundo e as cores. O resto espera por você na Casita do seu PC.|Ici tu étrennes le fond et les couleurs. Le reste t'attend dans la Casita de ton PC.|Hier bekommst du Hintergrund und Farben. Der Rest wartet in der Casita auf deinem PC.|Qui inauguri lo sfondo e i colori. Il resto ti aspetta nella Casita del tuo PC.|ここでは背景と色が使えます。残りはPCのCasitaで待っています。|여기서는 배경과 색상을 받아요. 나머지는 PC의 Casita에서 기다려요.|在这里可以用上背景和配色，其余的在电脑上的 Casita 里等你。
Abrir mi regalo|Open my gift|Abrir meu presente|Ouvrir mon cadeau|Mein Geschenk öffnen|Apri il mio regalo|ギフトを開ける|선물 열기|打开礼物
Último día|Last day|Último dia|Dernier jour|Letzter Tag|Ultimo giorno|最終日|마지막 날|最后一天
Queda 1 día|1 day left|Falta 1 dia|Plus que 1 jour|Noch 1 Tag|Manca 1 giorno|あと1日|1일 남음|还剩 1 天
Quedan {n} días|{n} days left|Faltam {n} dias|Plus que {n} jours|Noch {n} Tage|Mancano {n} giorni|あと{n}日|{n}일 남음|还剩 {n} 天
Todo esto ya es tuyo|All of this is yours now|Tudo isso já é seu|Tout ceci est à toi|Das gehört jetzt alles dir|Tutto questo è già tuo|これは全部あなたのものです|이제 모두 당신 거예요|这些都是你的了
Ponérmelo todo|Use it all|Usar tudo|Tout mettre|Alles anlegen|Usa tutto|全部つける|모두 적용|全部用上
Guardarlo en mi Casita|Keep it in my Casita|Guardar na minha Casita|Le garder dans ma Casita|In meiner Casita aufheben|Tienilo nella mia Casita|Casitaにしまう|Casita에 보관|收进我的 Casita
Guardar para después|Save for later|Guardar para depois|Garder pour plus tard|Für später aufheben|Conserva per dopo|後で使う|나중에 쓰기|留着以后用
REX ya va de estreno.|REX is all dressed up.|O REX já está de roupa nova.|REX a fait peau neuve.|REX hat sich neu eingekleidet.|REX sfoggia il nuovo look.|REXが新しい装いになりました。|REX가 새 단장을 했어요.|REX 换上了新装。
Guardado en tu Casita.|Saved in your Casita.|Guardado na sua Casita.|Rangé dans ta Casita.|In deiner Casita gespeichert.|Salvato nella tua Casita.|Casitaにしまいました。|Casita에 보관했어요.|已收进你的 Casita。
Guardado en tus fondos.|Saved in your backgrounds.|Guardado nos seus fundos.|Rangé dans tes fonds.|Bei deinen Hintergründen gespeichert.|Salvato nei tuoi sfondi.|背景に追加しました。|배경에 보관했어요.|已收进你的背景。
Tu regalo te espera.|Your gift is waiting.|Seu presente está esperando.|Ton cadeau t'attend.|Dein Geschenk wartet.|Il tuo regalo ti aspetta.|ギフトが待っています。|선물이 기다려요.|你的礼物在等你。
Abrirlo|Open it|Abrir|L'ouvrir|Öffnen|Aprilo|開ける|열기|打开
Tu regalo de lanzamiento|Your launch gift|Seu presente de lançamento|Ton cadeau de lancement|Dein Geschenk zum Start|Il tuo regalo di lancio|あなたのローンチギフト|당신의 출시 선물|你的发布礼物
Despegue|Liftoff|Decolagem|Décollage|Abheben|Decollo|打ち上げ|이륙|起飞
Fondo: Despegue|Background: Liftoff|Fundo: Decolagem|Fond : Décollage|Hintergrund: Abheben|Sfondo: Decollo|背景：打ち上げ|배경: 이륙|背景：起飞
Fondo «Despegue»|“Liftoff” background|Fundo «Decolagem»|Fond « Décollage »|Hintergrund „Abheben“|Sfondo «Decollo»|背景「打ち上げ」|‘이륙’ 배경|“起飞”背景
Fondo animado|Animated background|Fundo animado|Fond animé|Animierter Hintergrund|Sfondo animato|動く背景|움직이는 배경|动态背景
Colores «Despegue»|“Liftoff” colors|Cores «Decolagem»|Couleurs « Décollage »|Farben „Abheben“|Colori «Decollo»|カラー「打ち上げ」|‘이륙’ 색상|“起飞”配色
Para toda la app|For the whole app|Para o app todo|Pour toute l'app|Für die ganze App|Per tutta l'app|アプリ全体に|앱 전체에 적용|用于整个应用
Casco espacial|Space helmet|Capacete espacial|Casque spatial|Raumhelm|Casco spaziale|宇宙ヘルメット|우주 헬멧|太空头盔
Para cualquier mascota|For any pet|Para qualquer mascote|Pour n'importe quelle mascotte|Für jedes Maskottchen|Per qualsiasi mascotte|どのマスコットにも|모든 마스코트용|任何宠物都能戴
Cohete|Rocket|Foguete|Fusée|Rakete|Razzo|ロケット|로켓|火箭
Mueble de la Casita|Casita furniture|Móvel da Casita|Meuble de la Casita|Möbel für die Casita|Mobile della Casita|Casitaの家具|Casita 가구|Casita 家具
Cuadro del despegue|Liftoff picture|Quadro da decolagem|Tableau du décollage|Bild vom Start|Quadro del decollo|打ち上げの絵|이륙 액자|起飞挂画
Para la pared|For the wall|Para a parede|Pour le mur|Für die Wand|Per la parete|壁かざり|벽 장식|挂在墙上
Primera tripulación|First crew|Primeira tripulação|Premier équipage|Erste Crew|Primo equipaggio|最初のクルー|첫 번째 승무원|首批船员
Título y marco del perfil|Profile title and frame|Título e moldura do perfil|Titre et cadre du profil|Titel und Profilrahmen|Titolo e cornice del profilo|プロフィールの称号とフレーム|프로필 칭호와 테두리|个人资料称号和边框`.split("\n").forEach(r => { const c = r.split("|"); L.forEach((l, i) => { D[l][c[0].trim()] = c[i + 1]; }); });
})();
