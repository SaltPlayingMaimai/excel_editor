import { useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { open } from '@tauri-apps/plugin-dialog'
import './App.css'

function App() {
  const [status, setStatus] = useState('')
  const [queryResult, setQueryResult] = useState('')
  const [loading, setLoading] = useState(false)

  const handleLoadXlsx = async () => {
    try {
      const filePath = await open({
        filters: [{ name: 'Excel', extensions: ['xlsx', 'xls'] }],
        multiple: false,
      })
      if (!filePath) return

      setLoading(true)
      setStatus('正在加载...')
      const result = await invoke('load_xlsx', { xlsxPath: filePath })
      setStatus(result)

      // 加载成功后自动查询前 100 行预览
      const preview = await invoke('query_duckdb', {
        sql: 'SELECT * FROM sheet_data LIMIT 100;',
      })
      setQueryResult(preview)
    } catch (err) {
      setStatus(`错误: ${err}`)
    } finally {
      setLoading(false)
    }
  }

  return (
    <div style={{ padding: '20px' }}>
      <h1>Smart Super Excel</h1>
      <button onClick={handleLoadXlsx} disabled={loading}>
        {loading ? '加载中...' : '选择并加载 Excel 文件'}
      </button>
      {status && <p>{status}</p>}
      {queryResult && (
        <pre style={{ whiteSpace: 'pre-wrap', maxHeight: '500px', overflow: 'auto' }}>
          {queryResult}
        </pre>
      )}
    </div>
  )
}

export default App
