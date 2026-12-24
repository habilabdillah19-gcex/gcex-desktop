CREATE VIEW IF NOT EXISTS rekap_flitch AS
       SELECT f.rl_atas, f.rl_bawah,
              (SELECT COUNT(*) FROM digblock d WHERE d.rl_atas=f.rl_atas AND d.rl_bawah=f.rl_bawah) AS dig_block,
              (SELECT ROUND(SUM(ton),1) FROM digblock d WHERE d.rl_atas=f.rl_atas AND d.rl_bawah=f.rl_bawah) AS ton_rencana,
              (SELECT ROUND(SUM(ton*kadar)/NULLIF(SUM(CASE WHEN kadar IS NOT NULL THEN ton END),0),3) FROM digblock d WHERE d.rl_atas=f.rl_atas AND d.rl_bawah=f.rl_bawah) AS kadar_rencana,
              (SELECT COUNT(*) FROM asmined a WHERE a.rl_atas=f.rl_atas AND a.rl_bawah=f.rl_bawah) AS poligon_asmined,
              (SELECT ROUND(SUM(ton),1) FROM asmined a WHERE a.rl_atas=f.rl_atas AND a.rl_bawah=f.rl_bawah AND a.dihitung=1 AND a.aktif=1) AS ton_aktual,
              (SELECT ROUND(SUM(ton*kadar)/NULLIF(SUM(CASE WHEN kadar IS NOT NULL THEN ton END),0),3) FROM asmined a WHERE a.rl_atas=f.rl_atas AND a.rl_bawah=f.rl_bawah AND a.dihitung=1 AND a.aktif=1) AS kadar_aktual
       FROM (SELECT rl_atas, rl_bawah FROM digblock UNION SELECT rl_atas, rl_bawah FROM asmined) f
       ORDER BY f.rl_atas DESC