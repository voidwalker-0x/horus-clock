(() => {
  const SUPPORTED = ['en', 'pt-BR', 'es', 'fr'];

  const DICT = {
    en: {
      htmlLang: 'en',
      locale: 'en-US',
      pageTitle: 'Horus Clock — Desktop Clock & Focus Timer for Windows 11',
      pageDesc: 'Horus Clock is a free, open-source, offline Rust desktop clock with a focus timer, world clock, and native alarms for Windows 11.',
      privacyPageTitle: 'Privacy Policy — Horus Clock',

      navWorld: 'World Clock',
      navFeatures: 'Features',
      navInstall: 'Install',
      navFaq: 'FAQ',
      navGitHub: 'GitHub',
      navCta: 'Get Horus',
      navBackHome: 'Back to Home',
      langSwitchAria: 'Language switcher',

      heroTitle: 'Horus Clock for Windows 11',
      heroSub: 'Focus sessions, a 60fps timer, alarms that ring even when closed, and a live solar World Clock in one native Rust app.',
      heroBtnPrimary: 'Download for Windows 11',
      heroBtnSecondary: 'Source on GitHub',
      heroMeta: 'Windows 11 (x64) · {size} installer · English, Português (Brasil), Español, Français · GNU GPL-3.0',

      timerReady: 'READY',
      timerRunning: 'COUNTING DOWN',
      timerPaused: 'PAUSED',
      timerDone: 'COMPLETED',
      timerFloat: 'Float',
      timerExpand: 'Expand',
      timerLabelMin: '{m} min timer',
      timerStart: 'Start',
      timerPause: 'Pause',
      timerResetAria: 'Reset timer',

      worldSectionTitle: 'Compare time zones across day and night',
      worldSectionSub: 'Move the slider to check meeting hours ahead or behind your local city on a real-time day and night map.',
      worldTitle: 'World Clock',
      worldSubtitle: 'Time zones and live solar day/night cycle',
      worldCompare: 'Compare:',
      worldHourOne: 'hour',
      worldHourMany: 'hours',
      localTimeCity: 'Local time ({city})',
      cities: {
        new_york: 'New York',
        sao_paulo: 'São Paulo',
        london: 'London',
        madrid: 'Madrid',
        paris: 'Paris',
        dubai: 'Dubai',
        tokyo: 'Tokyo'
      },

      featuresTitle: 'Five tools in one small window',
      featuresSub: 'Alarms, focus timer, countdowns, stopwatch, and world clock launch fast and stay local on your PC.',

      featAlarmsTitle: 'Alarms that ring when the app is closed',
      featAlarmsBody: 'Active alarms schedule native Windows triggers with WakeToRun. Pick a centered alert window or a Windows notification, choose from 10 built-in chimes, or drop .mp3 and .wav files into the app sounds folder from Settings or the alarm window.',
      featAlarmsList1: 'Set weekly repeat days and custom snooze durations for each alarm.',
      featAlarmsList2: 'Switch alarm sounds on the fly while previewing inside the dialog.',
      featAlarmsList3: 'All audio decodes locally with zero internet connection.',

      alarmMockLabel1: 'Wake up',
      alarmMockNext1: 'Rings in 7h 12m · Solar Chimes',
      alarmMockSnooze1: 'Snooze 10m',
      alarmMockLabel2: 'Daily standup',
      alarmMockNext2: 'Rings in 9h 42m · Warm Chords',
      alarmMockSnooze2: 'Snooze 5m',
      alarmMockBadge: 'Offline folder ready',
      alarmMockCustom: 'Custom offline chime',

      featFocusTitle: 'Focus sessions with ambient sound',
      featFocusBody: 'Run 15 to 60 minute blocks, adjust your daily focus goal in 15-minute steps, keep a task list beside the dial, and loop Rain, Brown noise, or Fireplace audio.',
      featFocusList1: 'Built-in stereo Rain, Brown noise, and Fireplace loops fade smoothly.',
      featFocusList2: 'Completed minutes count up live during focus and reset at midnight.',
      featFocusList3: 'Switch to the Always-on-Top floating timer to keep a compact dial beside your work.',

      focusMockStatus: 'READY TO FOCUS',
      focusMockGoalTitle: 'Daily focus goal',
      focusMockGoalDesc: 'Updates minute by minute as you focus.',
      focusMockReset: 'Reset today',
      focusMockAmbientTitle: 'Ambient sound',
      focusMockPlaying: 'Playing: {name}',
      focusMockOff: 'Off',
      ambientRain: 'Rain',
      ambientBrown: 'Brown noise',
      ambientFireplace: 'Fireplace',

      spec1Title: 'Four built-in languages',
      spec1Body: 'English, Português (Brasil), Español, and Français. Horus opens in the language you pick in the installer and lets you switch anytime in Settings.',
      spec2Title: 'Pure Rust and local storage',
      spec2Body: 'Compiles to a native Windows binary inside a {size} installer. Alarms, timers, and preferences stay in your Windows user data folder with zero background tracking.',

      installTitle: 'Install in under a minute',
      installSub: 'Download the latest release directly from GitHub with verifiable SHA-256 checksums.',
      installStep1Title: 'Download the installer',
      installStep1Body: 'Get {installer} from the latest GitHub Release. It installs for your user account without administrator rights.',
      installStep2Title: 'Pass SmartScreen on first launch',
      installStep2Body: 'Open-source builds do not carry a paid EV certificate, so click More info, then Run anyway if Windows SmartScreen asks.',
      installStep3Title: 'Pick a language and start using it',
      installStep3Body: 'Horus opens in your installer language, arms active alarms in Windows Task Scheduler, and keeps running from the system tray.',
      installBtnPrimary: 'Download Installer (.exe)',
      installBtnSecondary: 'All GitHub Releases',

      faqTitle: 'Common questions',
      faqSub: 'Answers about closed-app alarms, custom sound files, privacy, and licenses.',
      faq1Q: 'Do alarms really ring if Horus is closed?',
      faq1A: 'Yes. Active alarms register lightweight triggers in Windows Task Scheduler so Windows wakes and opens the alert window on schedule.',
      faq2Q: 'How do I add my own offline alarm sounds?',
      faq2A: 'Use the folder button in Settings or the alarm dialog to open the app sounds folder, then place any .mp3 or .wav file inside. It shows up in the sound picker automatically.',
      faq3Q: 'Does Horus collect data or check the network automatically?',
      faq3A: 'No. Timers, alarms, tasks, and cities stay on your PC. Horus stays completely offline unless you click Check for updates in Settings yourself.',
      faq4Q: 'What licenses cover Horus and its maps?',
      faq4A: 'Horus is free software under GNU GPL-3.0. Its world map vector data comes from Natural Earth 1:50m (Public Domain), and bundled ambient audio carries CC0 1.0 or CC BY 4.0 notices.',

      footerTagline: 'Open-source desktop clock for Windows 11.',
      footerCredit: 'GNU GPL-3.0 · Map data: Natural Earth (Public Domain)',
      footerSource: 'Source',
      footerReleases: 'Releases',
      footerIssues: 'Issues',
      footerPrivacy: 'Privacy',

      privacyTitle: 'Privacy Policy',
      privacyEffective: 'Effective date: December 7, 2026',
      privacyHeading1: 'Everything stays on your PC',
      privacyP1: 'Horus does not collect, sell, send, or analyze personal data, usage metrics, crash reports, or device identifiers.',
      privacyP2: 'All alarms, saved timers, focus goals, task lists, selected cities, and preferences live in your local Windows user data folder on this PC. Diagnostic logs are also written only to your local machine.',
      privacyHeading2: 'Manual update checks',
      privacyP3: 'Horus does not make background network requests on startup. When you click Check for updates in Settings, it sends a single read-only request to GitHub Releases solely to compare version numbers, with no personal data attached.'
    },

    'pt-BR': {
      htmlLang: 'pt-BR',
      locale: 'pt-BR',
      pageTitle: 'Horus Clock — Relógio e Foco para Windows 11',
      pageDesc: 'Horus Clock é um relógio gratuito e open-source em Rust para Windows 11 com Sessões de Foco, alarmes que tocam com o app fechado, cronômetro e Relógio Mundial solar.',
      privacyPageTitle: 'Política de Privacidade — Horus Clock',

      navWorld: 'Relógio Mundial',
      navFeatures: 'Recursos',
      navInstall: 'Instalar',
      navFaq: 'Dúvidas',
      navGitHub: 'GitHub',
      navCta: 'Baixar Horus',
      navBackHome: 'Voltar ao início',
      langSwitchAria: 'Seletor de idioma',

      heroTitle: 'Horus Clock para Windows 11',
      heroSub: 'Sessões de foco, temporizador a 60fps, alarmes que tocam mesmo com o app fechado e Relógio Mundial com ciclo solar em um aplicativo nativo em Rust.',
      heroBtnPrimary: 'Baixar para Windows 11',
      heroBtnSecondary: 'Código no GitHub',
      heroMeta: 'Windows 11 (x64) · Instalador de {size} · English, Português (Brasil), Español, Français · GNU GPL-3.0',

      timerReady: 'PRONTO',
      timerRunning: 'EM CONTAGEM',
      timerPaused: 'PAUSADO',
      timerDone: 'CONCLUÍDO',
      timerFloat: 'Flutuar',
      timerExpand: 'Expandir',
      timerLabelMin: 'Temporizador de {m} min',
      timerStart: 'Iniciar',
      timerPause: 'Pausar',
      timerResetAria: 'Reiniciar temporizador',

      worldSectionTitle: 'Compare fusos horários entre o dia e a noite',
      worldSectionSub: 'Mova o controle para ver horários à frente ou atrás da sua cidade sobre o mapa solar em tempo real.',
      worldTitle: 'Relógio Mundial',
      worldSubtitle: 'Fusos horários e ciclo solar em tempo real',
      worldCompare: 'Comparar:',
      worldHourOne: 'hora',
      worldHourMany: 'horas',
      localTimeCity: 'Hora local ({city})',
      cities: {
        new_york: 'Nova York',
        sao_paulo: 'São Paulo',
        london: 'Londres',
        madrid: 'Madri',
        paris: 'Paris',
        dubai: 'Dubai',
        tokyo: 'Tóquio'
      },

      featuresTitle: 'Cinco ferramentas em uma janela leve',
      featuresSub: 'Alarmes, sessões de foco, temporizadores, cronômetro e relógio mundial abrem rápido e guardam tudo localmente.',

      featAlarmsTitle: 'Alarmes que tocam com o app fechado',
      featAlarmsBody: 'Alarmes ativos criam gatilhos nativos no Agendador de Tarefas do Windows com WakeToRun. Escolha janela central com fade ou notificação do Windows, use um dos 10 toques incluídos ou adicione seus arquivos .mp3 e .wav pelo botão da pasta de sons.',
      featAlarmsList1: 'Programe repetições por dia da semana e escolha o tempo de soneca de cada alarme.',
      featAlarmsList2: 'Troque o toque enquanto testa diretamente na janela do alarme.',
      featAlarmsList3: 'Todo o áudio roda localmente, sem depender de internet.',

      alarmMockLabel1: 'Acordar',
      alarmMockNext1: 'Toca em 7h 12m · Sinos Solares',
      alarmMockSnooze1: 'Soneca 10m',
      alarmMockLabel2: 'Reunião diária',
      alarmMockNext2: 'Toca em 9h 42m · Acordes Suaves',
      alarmMockSnooze2: 'Soneca 5m',
      alarmMockBadge: 'Pasta offline pronta',
      alarmMockCustom: 'Toque offline próprio',

      featFocusTitle: 'Sessões de foco com som ambiente',
      featFocusBody: 'Programe blocos de 15 a 60 minutos, ajuste sua meta diária em passos de 15 min, acompanhe tarefas ao lado do relógio e toque Chuva, Ruído marrom ou Lareira em estéreo.',
      featFocusList1: 'Loops estéreo embutidos de Chuva, Ruído marrom e Lareira com transição contínua.',
      featFocusList2: 'Os minutos concluídos sobem em tempo real durante o foco e zeram na virada do dia.',
      featFocusList3: 'Use o modo compacto Sempre no Topo para manter o contador visível ao lado de outro app.',

      focusMockStatus: 'PRONTO PARA FOCAR',
      focusMockGoalTitle: 'Meta diária de foco',
      focusMockGoalDesc: 'Atualiza minuto a minuto durante o foco.',
      focusMockReset: 'Zerar hoje',
      focusMockAmbientTitle: 'Som ambiente',
      focusMockPlaying: 'Tocando: {name}',
      focusMockOff: 'Desligado',
      ambientRain: 'Chuva',
      ambientBrown: 'Ruído marrom',
      ambientFireplace: 'Lareira',

      spec1Title: 'Quatro idiomas nativos',
      spec1Body: 'English, Português (Brasil), Español e Français. O Horus já abre no idioma escolhido na instalação e permite trocar a qualquer hora nas Configurações.',
      spec2Title: 'Rust puro e dados locais',
      spec2Body: 'Compilado em binário nativo com instalador de {size}. Alarmes, temporizadores e preferências ficam na pasta local de dados do usuário no Windows, sem coleta em segundo plano.',

      installTitle: 'Instale em menos de um minuto',
      installSub: 'Baixe a versão mais recente direto pelo GitHub Releases com hash SHA-256 verificável.',
      installStep1Title: 'Baixe o instalador',
      installStep1Body: 'Pegue o {installer} na última Release do GitHub. A instalação vale para o seu usuário e não pede senha de administrador.',
      installStep2Title: 'Confirme o SmartScreen ao abrir',
      installStep2Body: 'Como projetos abertos não possuem certificado comercial EV, clique em Mais informações e depois em Executar assim mesmo se o Windows perguntar.',
      installStep3Title: 'Escolha o idioma e comece a usar',
      installStep3Body: 'O Horus abre no idioma selecionado na instalação, mantém os alarmes armados no Windows e segue ativo na bandeja do sistema.',
      installBtnPrimary: 'Baixar Instalador (.exe)',
      installBtnSecondary: 'Todas as Releases',

      faqTitle: 'Perguntas frequentes',
      faqSub: 'Respostas sobre alarmes com o app fechado, sons offline, privacidade e licenças.',
      faq1Q: 'Os alarmes realmente tocam com o Horus fechado?',
      faq1A: 'Sim. Alarmes ativos registram tarefas leves no Agendador de Tarefas do Windows para despertar o sistema e abrir o alerta na hora marcada.',
      faq2Q: 'Como adiciono meus próprios toques offline?',
      faq2A: 'Use o botão de pasta nas Configurações ou na janela do alarme para abrir a pasta de sons do app e coloque arquivos .mp3 ou .wav lá dentro. Eles entram na lista automaticamente.',
      faq3Q: 'O Horus coleta dados ou acessa a rede sozinho?',
      faq3A: 'Não. Todos os dados ficam no seu computador. O Horus opera 100% offline e só consulta o GitHub Releases quando você clica em Verificar atualizações nas Configurações.',
      faq4Q: 'Qual licença cobre o Horus e o mapa?',
      faq4A: 'O Horus usa licença GNU GPL-3.0. Os vetores do mapa vêm da coleção Natural Earth 1:50m (Domínio Público) e os sons ambientes usam licenças CC0 1.0 ou CC BY 4.0.',

      footerTagline: 'Relógio open-source para Windows 11.',
      footerCredit: 'GNU GPL-3.0 · Dados do mapa: Natural Earth (Domínio Público)',
      footerSource: 'Código-fonte',
      footerReleases: 'Releases',
      footerIssues: 'Reportar erro',
      footerPrivacy: 'Privacidade',

      privacyTitle: 'Política de Privacidade',
      privacyEffective: 'Vigência: 7 de dezembro de 2026',
      privacyHeading1: 'Tudo fica no seu computador',
      privacyP1: 'O Horus não coleta, vende, envia nem analisa dados pessoais, métricas de uso, relatórios de erro ou identificadores do sistema.',
      privacyP2: 'Todos os alarmes, temporizadores salvos, metas de foco, listas de tarefas, cidades e preferências ficam gravados apenas na pasta local de dados do seu usuário no Windows. Registros de diagnóstico também ficam somente no seu computador.',
      privacyHeading2: 'Verificação manual de atualizações',
      privacyP3: 'O Horus não faz conexões em segundo plano ao abrir. Somente quando você clica em Verificar atualizações nas Configurações, o aplicativo envia uma requisição simples de leitura ao GitHub Releases para comparar versões, sem enviar dados pessoais.'
    },

    es: {
      htmlLang: 'es',
      locale: 'es-ES',
      pageTitle: 'Horus Clock — Reloj y Enfoque para Windows 11',
      pageDesc: 'Horus Clock es un reloj gratuito y abierto en Rust para Windows 11 con Sesiones de Enfoque, alarmas que suenan con la app cerrada, cronómetro y Reloj Mundial solar.',
      privacyPageTitle: 'Política de Privacidad — Horus Clock',

      navWorld: 'Reloj Mundial',
      navFeatures: 'Funciones',
      navInstall: 'Instalar',
      navFaq: 'Preguntas',
      navGitHub: 'GitHub',
      navCta: 'Obtener Horus',
      navBackHome: 'Volver al inicio',
      langSwitchAria: 'Selector de idioma',

      heroTitle: 'Horus Clock para Windows 11',
      heroSub: 'Sesiones de enfoque, temporizador a 60fps, alarmas que suenan con la app cerrada y Reloj Mundial solar en una aplicación nativa en Rust.',
      heroBtnPrimary: 'Descargar para Windows 11',
      heroBtnSecondary: 'Código en GitHub',
      heroMeta: 'Windows 11 (x64) · Instalador de {size} · English, Português (Brasil), Español, Français · GNU GPL-3.0',

      timerReady: 'LISTO',
      timerRunning: 'EN CUENTA REGRESIVA',
      timerPaused: 'EN PAUSA',
      timerDone: 'COMPLETADO',
      timerFloat: 'Flotar',
      timerExpand: 'Expandir',
      timerLabelMin: 'Temporizador de {m} min',
      timerStart: 'Iniciar',
      timerPause: 'Pausar',
      timerResetAria: 'Reiniciar temporizador',

      worldSectionTitle: 'Compara zonas horarias entre día y noche',
      worldSectionSub: 'Mueve el deslizador para revisar horarios antes o después de tu ciudad sobre el mapa solar en tiempo real.',
      worldTitle: 'Reloj Mundial',
      worldSubtitle: 'Zonas horarias y ciclo solar día/noche en tiempo real',
      worldCompare: 'Comparar:',
      worldHourOne: 'hora',
      worldHourMany: 'horas',
      localTimeCity: 'Hora local ({city})',
      cities: {
        new_york: 'Nueva York',
        sao_paulo: 'São Paulo',
        london: 'Londres',
        madrid: 'Madrid',
        paris: 'París',
        dubai: 'Dubái',
        tokyo: 'Tokio'
      },

      featuresTitle: 'Cinco herramientas en una ventana ligera',
      featuresSub: 'Alarmas, enfoque, temporizadores, cronómetro y reloj mundial arrancan al instante y guardan todo en tu equipo.',

      featAlarmsTitle: 'Alarmas que suenan con la app cerrada',
      featAlarmsBody: 'Las alarmas activas crean disparadores nativos en el Programador de tareas de Windows con WakeToRun. Elige ventana centrada con fundido o notificación de Windows, usa uno de los 10 tonos incluidos o añade archivos .mp3 y .wav desde el botón de carpeta de sonidos.',
      featAlarmsList1: 'Programa repeticiones por día de la semana y elige la duración de posponer en cada alarma.',
      featAlarmsList2: 'Cambia de tono mientras escuchas la vista previa dentro de la ventana.',
      featAlarmsList3: 'Todo el audio se decodifica localmente sin conexión.',

      alarmMockLabel1: 'Despertar',
      alarmMockNext1: 'Suena en 7h 12m · Campanas Solares',
      alarmMockSnooze1: 'Posponer 10m',
      alarmMockLabel2: 'Reunión diaria',
      alarmMockNext2: 'Suena en 9h 42m · Acordes Suaves',
      alarmMockSnooze2: 'Posponer 5m',
      alarmMockBadge: 'Carpeta sin conexión',
      alarmMockCustom: 'Tono propio sin conexión',

      featFocusTitle: 'Sesiones de enfoque con sonido ambiental',
      featFocusBody: 'Configura bloques de 15 a 60 minutos, ajusta tu meta diaria en pasos de 15 min, organiza tareas junto al reloj y combina Lluvia, Ruido marrón o Chimenea en estéreo.',
      featFocusList1: 'Bucles estéreo integrados de Lluvia, Ruido marrón y Chimenea con fundido continuo.',
      featFocusList2: 'Los minutos completados suben minuto a minuto al enfocar y se reinician cada día.',
      featFocusList3: 'Cambia al modo compacto Siempre visible para mantener el reloj junto a tu trabajo.',

      focusMockStatus: 'LISTO PARA ENFOCAR',
      focusMockGoalTitle: 'Meta diaria de enfoque',
      focusMockGoalDesc: 'Se actualiza minuto a minuto al enfocar.',
      focusMockReset: 'Reiniciar hoy',
      focusMockAmbientTitle: 'Sonido ambiental',
      focusMockPlaying: 'Reproduciendo: {name}',
      focusMockOff: 'Apagado',
      ambientRain: 'Lluvia',
      ambientBrown: 'Ruido marrón',
      ambientFireplace: 'Chimenea',

      spec1Title: 'Cuatro idiomas integrados',
      spec1Body: 'English, Português (Brasil), Español y Français. Horus abre en el idioma que elijas al instalar y permite cambiarlo cuando quieras en Ajustes.',
      spec2Title: 'Rust puro y almacenamiento local',
      spec2Body: 'Compilado en un binario nativo dentro de un instalador de {size}. Tus alarmas y preferencias permanecen en la carpeta local de datos de Windows sin rastreo.',

      installTitle: 'Instala en menos de un minuto',
      installSub: 'Descarga la última versión desde GitHub Releases con sumas SHA-256 verificables.',
      installStep1Title: 'Descarga el instalador',
      installStep1Body: 'Obtén {installer} en la última Release de GitHub. Se instala para tu usuario sin permisos de administrador.',
      installStep2Title: 'Confirma SmartScreen la primera vez',
      installStep2Body: 'Las compilaciones abiertas no llevan firma comercial EV, así que pulsa Más información y luego Ejecutar de todas formas si Windows pregunta.',
      installStep3Title: 'Elige tu idioma y empieza a usarlo',
      installStep3Body: 'Horus abre en el idioma del instalador, mantiene las alarmas listas en Windows y permanece en la bandeja del sistema.',
      installBtnPrimary: 'Descargar Instalador (.exe)',
      installBtnSecondary: 'Todas las Releases',

      faqTitle: 'Preguntas frecuentes',
      faqSub: 'Respuestas sobre alarmas cerradas, audios sin conexión, privacidad y licencias.',
      faq1Q: '¿Las alarmas suenan aunque cierre Horus?',
      faq1A: 'Sí. Cada alarma activa crea una tarea ligera en el Programador de tareas de Windows para despertar el sistema a su hora.',
      faq2Q: '¿Cómo añado mis propios tonos sin conexión?',
      faq2A: 'Pulsa el botón de carpeta en Ajustes o en la ventana de alarma para abrir la carpeta de sonidos de la app y coloca allí archivos .mp3 o .wav. Aparecen al instante en el selector.',
      faq3Q: '¿Horus recopila datos o usa la red por su cuenta?',
      faq3A: 'No. Todo queda en tu equipo. Horus funciona 100% sin conexión y solo consulta GitHub Releases cuando pulsas Buscar actualizaciones en Ajustes.',
      faq4Q: '¿Qué licencias cubren a Horus y al mapa?',
      faq4A: 'Horus usa GNU GPL-3.0. El mapa procede de Natural Earth 1:50m (Dominio Público) y los sonidos ambientales incluidos usan CC0 1.0 o CC BY 4.0.',

      footerTagline: 'Reloj abierto para Windows 11.',
      footerCredit: 'GNU GPL-3.0 · Datos del mapa: Natural Earth (Dominio Público)',
      footerSource: 'Código fuente',
      footerReleases: 'Releases',
      footerIssues: 'Incidencias',
      footerPrivacy: 'Privacidad',

      privacyTitle: 'Política de Privacidad',
      privacyEffective: 'Vigente desde: 7 de diciembre de 2026',
      privacyHeading1: 'Todo permanece en tu equipo',
      privacyP1: 'Horus no recopila, vende, envía ni analiza datos personales, estadísticas de uso, reportes de fallos ni identificadores del equipo.',
      privacyP2: 'Todas tus alarmas, temporizadores, metas de enfoque, tareas, ciudades y ajustes permanecen exclusivamente en la carpeta local de datos de tu usuario en Windows. Los registros de diagnóstico también se guardan solo en tu equipo.',
      privacyHeading2: 'Comprobación manual de actualizaciones',
      privacyP3: 'Horus no realiza conexiones en segundo plano al iniciar. Solo cuando pulsas Buscar actualizaciones en Ajustes, envía una única petición de lectura a GitHub Releases para comparar versiones sin adjuntar datos personales.'
    },

    fr: {
      htmlLang: 'fr',
      locale: 'fr-FR',
      pageTitle: 'Horus Clock — Horloge et Focus pour Windows 11',
      pageDesc: 'Horus Clock est une horloge open-source en Rust pour Windows 11 avec Sessions Focus, alarmes actives même fermée, chronomètre et Horloge Mondiale solaire.',
      privacyPageTitle: 'Politique de confidentialité — Horus Clock',

      navWorld: 'Horloge Mondiale',
      navFeatures: 'Fonctions',
      navInstall: 'Installer',
      navFaq: 'Questions',
      navGitHub: 'GitHub',
      navCta: 'Obtenir Horus',
      navBackHome: "Retour à l'accueil",
      langSwitchAria: 'Sélecteur de langue',

      heroTitle: 'Horus Clock pour Windows 11',
      heroSub: 'Sessions focus, minuteur à 60fps, alarmes actives même application fermée et Horloge Mondiale solaire dans une application native en Rust.',
      heroBtnPrimary: 'Télécharger pour Windows 11',
      heroBtnSecondary: 'Code sur GitHub',
      heroMeta: 'Windows 11 (x64) · Installateur {size} · English, Português (Brasil), Español, Français · GNU GPL-3.0',

      timerReady: 'PRÊT',
      timerRunning: 'EN COURS',
      timerPaused: 'EN PAUSE',
      timerDone: 'TERMINÉ',
      timerFloat: 'Flotter',
      timerExpand: 'Agrandir',
      timerLabelMin: 'Minuteur de {m} min',
      timerStart: 'Démarrer',
      timerPause: 'Pause',
      timerResetAria: 'Réinitialiser le minuteur',

      worldSectionTitle: 'Comparez les fuseaux entre le jour et la nuit',
      worldSectionSub: 'Déplacez le curseur pour vérifier les horaires avant ou après votre ville sur la carte solaire en direct.',
      worldTitle: 'Horloge Mondiale',
      worldSubtitle: 'Fuseaux horaires et cycle solaire jour/nuit en direct',
      worldCompare: 'Comparer :',
      worldHourOne: 'heure',
      worldHourMany: 'heures',
      localTimeCity: 'Heure locale ({city})',
      cities: {
        new_york: 'New York',
        sao_paulo: 'São Paulo',
        london: 'Londres',
        madrid: 'Madrid',
        paris: 'Paris',
        dubai: 'Dubaï',
        tokyo: 'Tokyo'
      },

      featuresTitle: 'Cinq outils dans une fenêtre légère',
      featuresSub: 'Alarmes, focus, minuteurs, chronomètre et horloge mondiale démarrent vite et gardent tout sur votre PC.',

      featAlarmsTitle: 'Des alarmes actives même fermée',
      featAlarmsBody: "Les alarmes actives s'enregistrent dans le Planificateur de tâches Windows avec WakeToRun. Choisissez une fenêtre centrée avec fondu ou une notification Windows, 10 sonneries incluses, ou ajoutez vos fichiers .mp3 et .wav via le bouton du dossier de sons.",
      featAlarmsList1: 'Programmez les jours de répétition et la durée du rappel pour chaque alarme.',
      featAlarmsList2: "Changez de sonnerie en direct pendant l'écoute dans la boîte de dialogue.",
      featAlarmsList3: "Tout l'audio est décodé localement sans connexion internet.",

      alarmMockLabel1: 'Réveil',
      alarmMockNext1: 'Sonne dans 7h 12m · Carillon Solaire',
      alarmMockSnooze1: 'Rappel 10m',
      alarmMockLabel2: 'Point quotidien',
      alarmMockNext2: 'Sonne dans 9h 42m · Accords Chaleureux',
      alarmMockSnooze2: 'Rappel 5m',
      alarmMockBadge: 'Dossier hors ligne',
      alarmMockCustom: 'Sonnerie locale personnalisée',

      featFocusTitle: 'Sessions focus avec son ambiant',
      featFocusBody: 'Lancez des blocs de 15 à 60 minutes, réglez votre objectif quotidien par paliers de 15 min, suivez vos tâches et écoutez Pluie, Bruit brun ou Cheminée en stéréo.',
      featFocusList1: 'Boucles stéréo intégrées de Pluie, Bruit brun et Cheminée avec transition fluide.',
      featFocusList2: 'Les minutes réalisées montent en direct pendant le focus et se réinitialisent chaque jour.',
      featFocusList3: 'Passez en mode compact Toujours visible pour garder le cadran à côté de votre travail.',

      focusMockStatus: 'PRÊT POUR LE FOCUS',
      focusMockGoalTitle: 'Objectif quotidien de focus',
      focusMockGoalDesc: 'Se met à jour minute par minute pendant le focus.',
      focusMockReset: 'Réinitialiser',
      focusMockAmbientTitle: 'Son ambiant',
      focusMockPlaying: 'Lecture : {name}',
      focusMockOff: 'Désactivé',
      ambientRain: 'Pluie',
      ambientBrown: 'Bruit brun',
      ambientFireplace: 'Cheminée',

      spec1Title: 'Quatre langues intégrées',
      spec1Body: "English, Português (Brasil), Español et Français. Horus s'ouvre dans la langue choisie lors de l'installation et reste modifiable dans Paramètres.",
      spec2Title: 'Rust pur et stockage local',
      spec2Body: 'Compilé en binaire natif avec un installateur de {size}. Vos données restent dans le dossier local de votre session Windows sans aucune télémétrie.',

      installTitle: "Installez en moins d'une minute",
      installSub: 'Téléchargez la dernière version sur GitHub Releases avec empreintes SHA-256 vérifiables.',
      installStep1Title: "Téléchargez l'installateur",
      installStep1Body: 'Récupérez {installer} depuis la dernière Release GitHub. Installation utilisateur sans droits administrateur.',
      installStep2Title: 'Validez SmartScreen au premier lancement',
      installStep2Body: "Les binaires ouverts n'ayant pas de signature commerciale EV, cliquez sur Informations complémentaires puis Exécuter quand même si Windows le demande.",
      installStep3Title: 'Choisissez votre langue et démarrez',
      installStep3Body: "Horus s'ouvre dans la langue d'installation, garde vos alarmes armées sous Windows et reste actif dans la zone de notification.",
      installBtnPrimary: 'Télécharger (.exe)',
      installBtnSecondary: 'Toutes les Releases',

      faqTitle: 'Questions fréquentes',
      faqSub: "Réponses sur les alarmes fermées, les sons hors ligne, la confidentialité et les licences.",
      faq1Q: "Les alarmes sonnent-elles vraiment si Horus est fermé ?",
      faq1A: "Oui. Les alarmes actives créent un déclencheur léger dans le Planificateur de tâches Windows pour ouvrir l'alerte à l'heure prévue.",
      faq2Q: 'Comment ajouter mes propres sonneries hors ligne ?',
      faq2A: "Cliquez sur le bouton dossier dans Paramètres ou la fenêtre d'alarme pour ouvrir le dossier de sons de l'app et déposez-y vos fichiers .mp3 ou .wav.",
      faq3Q: 'Horus collecte-t-il des données ou contacte-t-il le réseau ?',
      faq3A: 'Non. Tout reste sur votre PC. Horus fonctionne hors ligne par défaut et ne contacte GitHub Releases que si vous cliquez sur Vérifier les mises à jour dans Paramètres.',
      faq4Q: 'Quelles licences couvrent Horus et la carte ?',
      faq4A: 'Horus est sous GNU GPL-3.0. Les vecteurs cartographiques proviennent de Natural Earth 1:50m (Domaine Public) et les ambiances incluses utilisent CC0 1.0 ou CC BY 4.0.',

      footerTagline: 'Horloge open-source pour Windows 11.',
      footerCredit: 'GNU GPL-3.0 · Données carte : Natural Earth (Domaine Public)',
      footerSource: 'Code source',
      footerReleases: 'Releases',
      footerIssues: 'Signaler un bug',
      footerPrivacy: 'Confidentialité',

      privacyTitle: 'Politique de confidentialité',
      privacyEffective: "Date d'effet : 7 décembre 2026",
      privacyHeading1: 'Tout reste sur votre ordinateur',
      privacyP1: "Horus ne collecte, ne vend, n'envoie ni n'analyse aucune donnée personnelle, statistique d'utilisation ou identifiant d'appareil.",
      privacyP2: "Toutes vos alarmes, minuteurs, objectifs focus, tâches, villes et préférences restent dans le dossier local de données utilisateur de Windows sur ce PC. Les journaux techniques restent également locaux sur votre machine.",
      privacyHeading2: 'Vérification manuelle des mises à jour',
      privacyP3: "Horus n'effectue aucune requête réseau au démarrage. Uniquement lorsque vous cliquez sur Vérifier les mises à jour dans Paramètres, il envoie une simple requête en lecture vers GitHub Releases pour comparer les numéros de version, sans donnée personnelle."
    }
  };

  function detectInitialLang() {
    try {
      const saved = localStorage.getItem('horus_site_lang');
      if (saved && DICT[saved]) return saved;
    } catch (_) {}
    const nav = String(navigator.language || '').toLowerCase();
    if (nav.startsWith('pt')) return 'pt-BR';
    if (nav.startsWith('es')) return 'es';
    if (nav.startsWith('fr')) return 'fr';
    return 'en';
  }

  let currentLang = detectInitialLang();
  let releaseMeta = {
    sizeBytes: 11105473,
    installerName: 'HorusSetup-1.0.0.exe'
  };

  function getPack(code = currentLang) {
    return DICT[code] || DICT.en;
  }

  function formatSizeLabel(bytes, langCode) {
    const valid = Number.isFinite(bytes) && bytes > 0 ? bytes : 11105473;
    const mb = (valid / (1024 * 1024)).toFixed(1);
    if (langCode === 'fr') return `${mb.replace('.', ',')} Mo`;
    if (langCode === 'pt-BR' || langCode === 'es') return `${mb.replace('.', ',')} MB`;
    return `${mb} MB`;
  }

  function releaseVars() {
    return {
      size: formatSizeLabel(releaseMeta.sizeBytes, currentLang),
      installer: releaseMeta.installerName || 'HorusSetup-1.0.0.exe'
    };
  }

  function translate(key, vars) {
    const p = getPack();
    let str = p[key] !== undefined ? p[key] : (DICT.en[key] !== undefined ? DICT.en[key] : key);
    if (vars && typeof str === 'string') {
      Object.keys(vars).forEach(k => {
        str = str.replace(new RegExp(`\\{${k}\\}`, 'g'), String(vars[k]));
      });
    }
    return str;
  }

  function refreshTranslatedNodes() {
    const vars = releaseVars();
    document.querySelectorAll('[data-i18n]').forEach(el => {
      const k = el.getAttribute('data-i18n');
      if (k) el.textContent = translate(k, vars);
    });
  }

  function applySiteLanguage(langCode) {
    if (!SUPPORTED.includes(langCode)) langCode = 'en';
    currentLang = langCode;
    try {
      localStorage.setItem('horus_site_lang', currentLang);
    } catch (_) {}

    const p = getPack();
    document.documentElement.lang = p.htmlLang || 'en';
    if (document.body && document.body.dataset.page === 'privacy') {
      document.title = p.privacyPageTitle;
    } else {
      document.title = p.pageTitle;
    }
    const metaDesc = document.querySelector('meta[name="description"]');
    if (metaDesc && p.pageDesc) metaDesc.setAttribute('content', p.pageDesc);

    refreshTranslatedNodes();
    document.querySelectorAll('[data-i18n-aria]').forEach(el => {
      const k = el.getAttribute('data-i18n-aria');
      if (k) el.setAttribute('aria-label', translate(k));
    });
    document.querySelectorAll('[data-site-lang]').forEach(btn => {
      const active = btn.dataset.siteLang === currentLang;
      btn.setAttribute('data-active', active ? 'true' : 'false');
      btn.setAttribute('aria-pressed', active ? 'true' : 'false');
    });

    window.dispatchEvent(new CustomEvent('horus:langchange', { detail: { lang: currentLang } }));
  }

  function setReleaseMeta(meta) {
    if (!meta || typeof meta !== 'object') return;
    if (Number.isFinite(meta.sizeBytes) && meta.sizeBytes > 0) {
      releaseMeta.sizeBytes = meta.sizeBytes;
    }
    if (typeof meta.installerName === 'string' && meta.installerName.trim()) {
      releaseMeta.installerName = meta.installerName.trim();
    }
    refreshTranslatedNodes();
  }

  document.querySelectorAll('[data-site-lang]').forEach(btn => {
    btn.addEventListener('click', () => applySiteLanguage(btn.dataset.siteLang));
  });

  window.HORUS_SITE_I18N = {
    t: translate,
    pack: () => getPack(),
    lang: () => currentLang,
    setLang: applySiteLanguage,
    setReleaseMeta
  };

  applySiteLanguage(currentLang);
})();
