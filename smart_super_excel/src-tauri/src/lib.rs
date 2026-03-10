use tauri::Manager;
use tauri_plugin_shell::ShellExt;

#[tauri::command]
async fn load_xlsx(app: tauri::AppHandle, xlsx_path: String) -> Result<String, String> {
    // 获取 app data 目录存放数据库
    let app_data_dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&app_data_dir).map_err(|e| e.to_string())?;

    let db_path = app_data_dir.join("db.duckdb");

    // 将 Windows 反斜杠路径转为正斜杠，DuckDB SQL 兼容
    let normalized_path = xlsx_path.replace('\\', "/");

    let sql = format!(
        "CREATE OR REPLACE TABLE sheet_data AS SELECT * FROM read_xlsx('{}');",
        normalized_path.replace('\'', "''")
    );

    let output = app
        .shell()
        .sidecar("duckdb")
        .map_err(|e| e.to_string())?
        .args([db_path.to_string_lossy().as_ref(), &sql])
        .output()
        .await
        .map_err(|e| e.to_string())?;

    if output.status.success() {
        Ok(format!(
            "已成功加载 xlsx 到 DuckDB: {}",
            String::from_utf8_lossy(&output.stdout)
        ))
    } else {
        Err(format!(
            "DuckDB 执行失败: {}",
            String::from_utf8_lossy(&output.stderr)
        ))
    }
}

#[tauri::command]
async fn query_duckdb(app: tauri::AppHandle, sql: String) -> Result<String, String> {
    let app_data_dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    let db_path = app_data_dir.join("db.duckdb");

    if !db_path.exists() {
        return Err("数据库尚未创建，请先加载 xlsx 文件".to_string());
    }

    let output = app
        .shell()
        .sidecar("duckdb")
        .map_err(|e| e.to_string())?
        .args([db_path.to_string_lossy().as_ref(), &sql])
        .output()
        .await
        .map_err(|e| e.to_string())?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    } else {
        Err(format!(
            "DuckDB 查询失败: {}",
            String::from_utf8_lossy(&output.stderr)
        ))
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![load_xlsx, query_duckdb])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
