ARCHIVO="/app/scripts/registro_agente_${AGENT_IP}.txt"
echo "----------------------------------------" >> $ARCHIVO
echo "[$(date +'%H:%M:%S')] [INICIO] Detectando llegada a casa..." >> $ARCHIVO
sleep 2
echo "[$(date +'%H:%M:%S')] Seguridad desactivada. Activando rutinas en paralelo." >> $ARCHIVO