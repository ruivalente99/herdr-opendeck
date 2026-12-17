(function () {
  let ws = null;
  let piUuid = null;
  let actionContext = null;
  let settings = {};
  let onLoadCallback = null;

  window.HerdrPI = {
    init(defaults, onLoad) {
      settings = { ...defaults };
      onLoadCallback = onLoad;
    },
    getSettings() {
      return settings;
    },
    save(patch) {
      settings = { ...settings, ...patch };
      const ctx = actionContext || piUuid;
      if (ws && ws.readyState === WebSocket.OPEN && ctx) {
        ws.send(
          JSON.stringify({
            event: "setSettings",
            context: ctx,
            payload: settings,
          })
        );
      }
    },
  };

  window.connectElgatoStreamDeckSocket = function (inPort, inUUID, inRegisterEvent, _inInfo, inActionInfo) {
    piUuid = inUUID;
    try {
      const parsed = JSON.parse(inActionInfo || "{}");
      actionContext = parsed.context || inUUID;
      if (parsed.payload && parsed.payload.settings) {
        settings = { ...settings, ...parsed.payload.settings };
      }
    } catch {
      actionContext = inUUID;
    }

    if (onLoadCallback) onLoadCallback(settings);

    ws = new WebSocket(`ws://127.0.0.1:${inPort}`);
    ws.onopen = () => {
      ws.send(JSON.stringify({ event: inRegisterEvent, uuid: piUuid }));
      ws.send(JSON.stringify({ event: "getSettings", context: actionContext }));
    };
    ws.onmessage = (evt) => {
      try {
        const msg = JSON.parse(evt.data);
        if (msg.event === "didReceiveSettings" && msg.payload && msg.payload.settings) {
          settings = { ...settings, ...msg.payload.settings };
          if (onLoadCallback) onLoadCallback(settings);
        }
      } catch {}
    };
  };
})();
