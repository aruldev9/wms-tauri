use tauri::webview::PageLoadEvent;

const MOBILE_BRIDGE_SCRIPT: &str = r#"
(function () {
  if (window.__semogaTauriBridgeInstalled) { return; }
  window.__semogaTauriBridgeInstalled = true;

  var tauri = window.__TAURI__;
  if (!tauri || !tauri.core || typeof tauri.core.invoke !== 'function') { return; }

  // Tandai iOS supaya safe-area & floating navbar webapp aktif otomatis
  try {
    if (/iPhone|iPad|iPod/i.test(navigator.userAgent || '')) {
      document.documentElement.classList.add('ios-pwa');
    }
  } catch (e) {}

  // Bridge Scanner Barcode/QR Native (sesuai kontrak mobile-scanner.js)
  if (!window.InfiNativeScanner) {
    window.InfiNativeScanner = Object.freeze({
      isAvailable: function () { return true; },
      scan: function () {
        return tauri.core.invoke('plugin:barcode-scanner|scan', {
          windowed: false,
          formats: []
        }).then(function (res) {
          return res && res.content ? res.content : '';
        });
      }
    });
  }

  // Bridge Geolocation Native (presisi iOS & Android)
  try {
    var watchTimers = {};
    var nextWatchId = 1;

    function getNativePos(options) {
      var opts = options || {};
      return tauri.core.invoke('plugin:geolocation|get_current_position', {
        options: {
          enableHighAccuracy: opts.enableHighAccuracy !== false,
          timeout: typeof opts.timeout === 'number' ? opts.timeout : 15000,
          maximumAge: typeof opts.maximumAge === 'number' ? opts.maximumAge : 0
        }
      });
    }

    var geoBridge = {
      getCurrentPosition: function (success, error, options) {
        getNativePos(options)
          .then(function (pos) { if (typeof success === 'function') success(pos); })
          .catch(function (err) {
            if (typeof error === 'function') {
              error({ code: 2, message: String(err || 'Gagal membaca GPS') });
            }
          });
      },
      watchPosition: function (success, error, options) {
        var id = nextWatchId++;
        var stopped = false;

        function poll() {
          if (stopped) return;
          getNativePos(options)
            .then(function (pos) { if (!stopped && typeof success === 'function') success(pos); })
            .catch(function (err) {
              if (!stopped && typeof error === 'function') {
                error({ code: 2, message: String(err || 'Gagal membaca GPS') });
              }
            });
        }

        poll();
        watchTimers[id] = {
          stop: function () { stopped = true; },
          interval: setInterval(poll, 4000)
        };
        return id;
      },
      clearWatch: function (id) {
        var item = watchTimers[id];
        if (item) {
          item.stop();
          clearInterval(item.interval);
          delete watchTimers[id];
        }
      }
    };

    Object.defineProperty(navigator, 'geolocation', {
      value: geoBridge,
      configurable: true
    });
  } catch (e) {}
})();
"#;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default()
        .plugin(tauri_plugin_os::init())
        .on_page_load(|window, payload| {
            if matches!(payload.event(), PageLoadEvent::Finished) {
                let _ = window.eval(MOBILE_BRIDGE_SCRIPT);
            }
        });

    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        builder = builder
            .plugin(tauri_plugin_barcode_scanner::init())
            .plugin(tauri_plugin_geolocation::init());
    }

    builder
        .run(tauri::generate_context!())
        .expect("Gagal menjalankan aplikasi Tauri Semoga Makmur");
}
