# Partidas al día con REX cerrado, en el Android emulado: empareja REX con un PC de mentira, lo cierra, y comprueba que
# la tarea de Android (RexAlDia.kt) despierta sola y le pregunta al PC quién es (/api/soy). Firmado: CAZU
import hashlib, http.server, json, subprocess, threading, time, urllib.request
import websocket
P, LLAVE, PUERTO = "com.cazu.rex.movil", "llave-de-prueba", 47899
sha = lambda t: hashlib.sha256(t.encode()).hexdigest()
def adb(*a): return subprocess.run(["adb", *a], capture_output=True, text=True).stdout.strip()

llego = threading.Event()
class PC(http.server.BaseHTTPRequestHandler):
    def do_POST(s):
        d = json.loads(s.rfile.read(int(s.headers.get("Content-Length", 0))) or b"{}")
        print("PC:", s.path, d, flush=True)
        if s.path == "/api/soy" and d.get("quien") == sha(sha(LLAVE))[:16]: llego.set()
        s.send_response(404); s.end_headers()
    do_GET = do_POST
    def log_message(s, *a): pass
threading.Thread(target=http.server.ThreadingHTTPServer(("0.0.0.0", PUERTO), PC).serve_forever, daemon=True).start()

def en_rex(js):
    pid = adb("shell", "pidof", P).split()[0]
    adb("forward", "tcp:9334", "localabstract:webview_devtools_remote_" + pid)
    h = [h for h in json.load(urllib.request.urlopen("http://127.0.0.1:9334/json", timeout=10)) if h["type"] == "page"][0]
    w = websocket.create_connection(h["webSocketDebuggerUrl"], timeout=20, suppress_origin=True)
    w.send(json.dumps({"id": 1, "method": "Runtime.evaluate", "params": {"expression": js, "awaitPromise": True, "returnByValue": True}}))
    return json.loads(w.recv())["result"]

adb("shell", "am", "force-stop", P)
adb("shell", "monkey", "-p", P, "1")
pc = {"base": f"http://10.0.2.2:{PUERTO}", "llave": LLAVE, "nombre": "PC de prueba"}
r = None
for _ in range(20):
    time.sleep(3)
    try: r = en_rex(f"window.__TAURI_INTERNALS__.invoke('al_dia_config', {{ pc: {json.dumps(pc)} }}).then(JSON.stringify)")
    except Exception as e: r = repr(e); continue
    if "exceptionDetails" not in r: break
print("config:", r)
tarea = adb("shell", "dumpsys", "jobscheduler", P)
assert "RexAlDia" in tarea, "la tarea no quedó programada"
# Se cierra como lo hace Android por memoria (force-stop borraría la tarea).
adb("shell", "input", "keyevent", "HOME"); time.sleep(4)
adb("shell", "am", "kill", P); time.sleep(2)
print("procesos antes:", adb("shell", "pidof", P) or "ninguno")
llego.clear(); adb("logcat", "-c")
print(adb("shell", "cmd", "jobscheduler", "run", "-f", P, "4601"))
bien = llego.wait(40)
print(adb("logcat", "-d", "-s", "RexAlDia:*", "AndroidRuntime:E", "DEBUG:*")[-3000:])
assert bien, "la tarea no le preguntó nada al PC"
print("BIEN: con REX cerrado, la tarea de Android llega al PC")
