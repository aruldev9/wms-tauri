use tauri::{WebviewUrl, WebviewWindowBuilder};

const MOBILE_BRIDGE_SCRIPT: &str = r#"
(function installBridge() {
  if (window.__semogaTauriBridgeInstalled) { return; }

  var invoke = (window.__TAURI__ && window.__TAURI__.core && window.__TAURI__.core.invoke)
    || (window.__TAURI_INTERNALS__ && window.__TAURI_INTERNALS__.invoke);
  if (typeof invoke !== 'function') {
    setTimeout(installBridge, 30);
    return;
  }
  window.__semogaTauriBridgeInstalled = true;

  // Tandai iOS supaya safe-area & floating navbar webapp aktif otomatis
  try {
    if (/iPhone|iPad|iPod/i.test(navigator.userAgent || '')) {
      document.documentElement.classList.add('ios-pwa');
    }
  } catch (e) {}

  // Bridge Scanner Barcode/QR Native (sesuai kontrak mobile-scanner.js)
  if (!window.InfiNativeScanner) {
    function ensureCameraPermission() {
      return invoke('plugin:barcode-scanner|check_permissions')
        .then(function (status) {
          if (status && status.camera === 'granted') { return true; }
          return invoke('plugin:barcode-scanner|request_permissions')
            .then(function (res) {
              return !!(res && res.camera === 'granted');
            });
        })
        .catch(function () { return true; });
    }
    window.InfiNativeScanner = Object.freeze({
      isAvailable: function () { return true; },
      scan: function () {
        return ensureCameraPermission().then(function () {
          return invoke('plugin:barcode-scanner|scan', {
            windowed: false,
            formats: []
          });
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
    var permInFlight = null;

    function ensureGeoPermission() {
      if (permInFlight) { return permInFlight; }
      permInFlight = invoke('plugin:geolocation|check_permissions')
        .then(function (status) {
          if (status && (status.location === 'granted' || status.coarseLocation === 'granted')) {
            return true;
          }
          return invoke('plugin:geolocation|request_permissions', {
            permissions: ['location', 'coarseLocation']
          }).catch(function () {
            return invoke('plugin:geolocation|request_permissions', {
              permissions: ['location']
            });
          }).then(function (res) {
            return !!(res && (res.location === 'granted' || res.coarseLocation === 'granted'));
          });
        })
        .catch(function () { return false; })
        .then(function (ok) {
          permInFlight = null;
          return ok;
        });
      return permInFlight;
    }

    function invokePos(highAcc, timeoutMs, maxAgeMs) {
      return invoke('plugin:geolocation|get_current_position', {
        options: {
          enableHighAccuracy: highAcc,
          timeout: timeoutMs,
          maximumAge: maxAgeMs
        }
      });
    }

    function getNativePos(options) {
      var opts = options || {};
      var highAcc = opts.enableHighAccuracy !== false;
      var timeoutMs = typeof opts.timeout === 'number' ? opts.timeout : 12000;
      var maxAgeMs = typeof opts.maximumAge === 'number' ? opts.maximumAge : 5000;
      return ensureGeoPermission().then(function () {
        return invokePos(highAcc, timeoutMs, maxAgeMs).catch(function (err) {
          if (highAcc) {
            return invokePos(false, 8000, 30000);
          }
          throw err;
        });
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
        .setup(|app| {
            let url = "https://app.infiapp.my.id"
                .parse()
                .expect("URL server tidak valid");
            #[allow(unused_mut)]
            let mut win_builder = WebviewWindowBuilder::new(
                app,
                "main",
                WebviewUrl::External(url),
            )
            .initialization_script(MOBILE_BRIDGE_SCRIPT);

            #[cfg(desktop)]
            {
                win_builder = win_builder
                    .title("Semoga Makmur")
                    .inner_size(414.0, 896.0);
            }

            win_builder.build()?;
            Ok(())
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
