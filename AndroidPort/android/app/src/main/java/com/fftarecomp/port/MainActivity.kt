package com.fftarecomp.port

import android.content.Context
import android.content.Intent
import android.content.pm.ActivityInfo
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Environment
import android.hardware.input.InputManager
import android.provider.Settings
import android.view.InputDevice
import android.view.KeyEvent
import android.view.MotionEvent
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.compose.setContent
import androidx.activity.result.contract.ActivityResultContracts
import androidx.appcompat.app.AppCompatActivity
import androidx.compose.foundation.Image
import androidx.compose.ui.res.painterResource
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeout
import java.io.File
import java.util.concurrent.atomic.AtomicInteger

private val Paper = Color(0xFFF6EBD0)
private val Ink = Color(0xFF302519)
private val Gold = Color(0xFFB68B35)
private val Forest = Color(0xFF14231C)
private fun previewBuildLabel() = "${BuildConfig.VERSION_NAME} (build ${BuildConfig.VERSION_CODE})"

private fun readSaveImport(context:Context,uri:android.net.Uri,limit:Int):ByteArray =
    context.contentResolver.openInputStream(uri)?.use { source ->
        val output=java.io.ByteArrayOutputStream()
        val buffer=ByteArray(8192);var total=0
        while(true) {
            val count=source.read(buffer);if(count<0)break
            total+=count;require(total<=limit){"Selected save file is too large"}
            output.write(buffer,0,count)
        }
        output.toByteArray()
    } ?: error("Cannot open the selected file")

/** Separate sources prevent releasing a touch button from releasing a held controller button. */
class GameInput {
    val buttons = AtomicInteger(0)
    private val sources = mutableMapOf<String, Int>()
    @Synchronized fun set(source: String, mask: Int) {
        if (mask == 0) sources.remove(source) else sources[source] = mask
        buttons.set(sources.values.fold(0) { value, next -> value or next })
    }
    @Synchronized fun clear() { sources.clear(); buttons.set(0) }
}

@Stable
class GameSettings(context: Context) {
    private val prefs = context.getSharedPreferences("video_audio_input", Context.MODE_PRIVATE)
    val touch=TouchLayout(context)
    var aspect by mutableStateOf(AspectMode.entries.getOrElse(prefs.getInt("aspect",AspectMode.DEVICE.ordinal)) { AspectMode.DEVICE })
    var zoom by mutableIntStateOf(prefs.getInt("zoom",0).coerceIn(0,ViewConfig.maxZoom(aspect)))
    var sound by mutableStateOf(prefs.getBoolean("sound",true))
    var volume by mutableFloatStateOf(prefs.getFloat("volume",0.8f).coerceIn(0f,1f))
    var brightness by mutableFloatStateOf(prefs.getFloat("brightness",1f).coerceIn(.5f,1.5f))
    var screenProfile by mutableStateOf(ScreenProfile.entries.getOrElse(prefs.getInt("screen_profile",0)){ScreenProfile.RAW})
    // -1 selects the profile's default, as in the desktop menu.
    var screenDarken by mutableFloatStateOf(prefs.getFloat("screen_darken",-1f).coerceIn(-1f,1f))
    var gridStrength by mutableFloatStateOf(prefs.getFloat("grid_strength",-1f).coerceIn(-1f,1f))
    var scalingMode by mutableStateOf(runCatching { ScalingMode.valueOf(prefs.getString("scaling_mode","NEAREST")!!) }.getOrDefault(ScalingMode.NEAREST))
    var fpsDisplay by mutableStateOf(FpsDisplay.entries.getOrElse(prefs.getInt("fps_display",0)){FpsDisplay.OFF})
    var menuTransparency by mutableFloatStateOf(prefs.getFloat("menu_transparency",0f).coerceIn(0f,1f))
    var controls by mutableStateOf(prefs.getBoolean("controls",true))
    var opacity by mutableFloatStateOf(prefs.getFloat("opacity",0.65f).coerceIn(0.2f,1f))
    var controlSize by mutableFloatStateOf(prefs.getFloat("size",1f).coerceIn(0.75f,1.25f))
    var bubbleSize by mutableFloatStateOf(prefs.getFloat("bubble_size",1f).coerceIn(.5f,2f))
    var bubbleLength by mutableFloatStateOf(prefs.getFloat("bubble_length",1f).coerceIn(1f,2f))
    var multiplier by mutableIntStateOf(prefs.getInt("speed",2).coerceIn(2,8))
    var audioMode by mutableStateOf(FastAudio.entries.getOrElse(prefs.getInt("ff_audio",0)){FastAudio.NORMAL})
    var touchVisible by mutableStateOf(true)
    var controllerConnected by mutableStateOf(false)
    var fastForward by mutableStateOf(false)
    var holdFast by mutableStateOf(false)
    val pad=PadBindings().apply {
        PadAction.entries.forEach{action->
            runCatching{PadControl.valueOf(prefs.getString("pad_"+action.name,action.default.name)!!)}
                .getOrNull()?.let{bindings[action]=it}
        }
        leftStickMovement=prefs.getBoolean("pad_left_stick",true)
    }
    val keyboard = KeyboardBindings(PadAction.entries.mapNotNull { action ->
        val key = "keyboard_" + action.name
        if (prefs.contains(key)) action to runCatching { prefs.getInt(key, KeyboardBindings.defaults.getValue(action)) }
            .getOrDefault(KeyEvent.KEYCODE_UNKNOWN) else null
    }.toMap())
    var keyboardRevision by mutableIntStateOf(0)
    var keyboardCapture by mutableStateOf<PadAction?>(null)
    private val fastSources = mutableSetOf<String>()
    fun setFast(source: String, down: Boolean) {
        if (down) fastSources.add(source) else fastSources.remove(source)
        holdFast = fastSources.isNotEmpty()
    }
    fun clearPhysical() { pad.clear(); keyboard.clear(); fastSources.clear(); holdFast = false }
    fun bindKeyboard(key: Int) {
        val action = keyboardCapture ?: return
        if (keyboard.assign(action, key)) { keyboardCapture = null; keyboardRevision++; saveKeyboard() }
    }
    fun saveKeyboard() {
        prefs.edit().apply { PadAction.entries.forEach { putInt("keyboard_" + it.name, keyboard.bindings.getValue(it)) } }.apply()
    }
    var bindingRevision by mutableIntStateOf(0)
    var captureAction by mutableStateOf<PadAction?>(null)
    var pauseRequest by mutableIntStateOf(0)
    fun bind(action:PadAction,button:PadControl){
        pad.assign(action,button);captureAction=null;bindingRevision++;savePad()
    }
    fun savePad(){
        prefs.edit().apply {
            PadAction.entries.forEach{putString("pad_"+it.name,pad.bindings.getValue(it).name)}
            putBoolean("pad_left_stick",pad.leftStickMovement)
        }.apply()
    }
    fun captureKey(event:KeyEvent):Boolean{
        val action=captureAction?:return false
        val button=PadControl.fromKey(event.keyCode)?:return false
        if(event.action==KeyEvent.ACTION_DOWN && event.repeatCount==0)bind(action,button)
        return true
    }
    fun captureMotion(event:MotionEvent):Boolean{
        val action=captureAction?:return false
        PadControl.axes{event.getAxisValue(it)}.firstOrNull()?.let{bind(action,it)}
        return true
    }
    @Volatile var inputActive = false
    fun zoomBy(delta: Int) { zoom=(zoom+delta).coerceIn(0,ViewConfig.maxZoom(aspect));save() }
    fun save() { prefs.edit().putInt("aspect",aspect.ordinal).putInt("zoom",zoom)
        .putBoolean("sound",sound).putFloat("volume",volume).putBoolean("controls",controls)
        .putFloat("opacity",opacity).putFloat("size",controlSize).putInt("speed",multiplier).putInt("ff_audio",audioMode.ordinal)
        .putFloat("bubble_size",bubbleSize).putFloat("bubble_length",bubbleLength)
        .putFloat("brightness",brightness).putInt("screen_profile",screenProfile.ordinal)
        .putFloat("screen_darken",screenDarken).putFloat("grid_strength",gridStrength).putString("scaling_mode",scalingMode.name).putInt("fps_display",fpsDisplay.ordinal)
        .putFloat("menu_transparency",menuTransparency).apply() }
}

class MainActivity : AppCompatActivity(), InputManager.InputDeviceListener {
    private val input = GameInput()
    private lateinit var settings: GameSettings
    private var inGame = false
    private lateinit var inputManager: InputManager
    private fun isController(device:InputDevice?):Boolean = device!=null && ControllerInput.recognizes(0,device.sources)
    private fun refreshControllers() {
        val connected=InputDevice.getDeviceIds().any{isController(InputDevice.getDevice(it))}
        if(connected!=settings.controllerConnected) {
            input.clear();settings.clearPhysical()
            settings.controllerConnected=connected
            settings.touchVisible=!connected
        }
    }
    override fun onInputDeviceAdded(deviceId:Int)=refreshControllers()
    override fun onInputDeviceRemoved(deviceId:Int) {
        input.clear(); settings.clearPhysical(); refreshControllers()
    }
    override fun onInputDeviceChanged(deviceId:Int)=refreshControllers()
    private fun useController() {
        if(settings.touchVisible){input.clear();settings.clearPhysical()
            if(BuildConfig.DEBUG)android.util.Log.d("FFTAInput","controller: touch overlay hidden")}
        settings.touchVisible=false
        
    }
    override fun dispatchTouchEvent(event:MotionEvent):Boolean {
        if(inGame && event.actionMasked==MotionEvent.ACTION_DOWN &&
            event.getToolType(0)==MotionEvent.TOOL_TYPE_FINGER) settings.touchVisible=true
        return super.dispatchTouchEvent(event)
    }
    override fun onDestroy() {
        inputManager.unregisterInputDeviceListener(this)
        super.onDestroy()
    }
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        settings = GameSettings(this)
        inputManager=getSystemService(Context.INPUT_SERVICE) as InputManager
        inputManager.registerInputDeviceListener(this,null)
        refreshControllers()
        setContent {
            MaterialTheme(colorScheme=lightColorScheme(primary=Ink,onPrimary=Paper,
                secondary=Gold,background=Forest,surface=Paper,onSurface=Ink)) {
                MainScreen(settings,input) { inGame=it }
            }
        }
    }
    override fun onPause() { input.clear();settings.clearPhysical();super.onPause() }
    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (!hasFocus && ::settings.isInitialized) { input.clear(); settings.clearPhysical() }
    }
    private fun routeActions(source: String, changes: List<Pair<PadAction, Boolean>>) {
        for((action,down) in changes){
            if(action.mask!=0)input.set(source+":"+action.name,if(down)action.mask else 0)
            else when(action){
                PadAction.FAST->settings.setFast(source,down)
                PadAction.TOGGLE_FAST->if(down)settings.fastForward=!settings.fastForward
                PadAction.ZOOM_IN->if(down)settings.zoomBy(-1)
                PadAction.ZOOM_OUT->if(down)settings.zoomBy(1)
                PadAction.PAUSE->if(down){settings.pauseRequest++;input.clear();settings.clearPhysical()}
                else->Unit
            }
        }
    }
    private fun routePad(source: String, held: Set<PadControl>) =
        routeActions("pad", settings.pad.update(source, held))

    override fun dispatchKeyEvent(event: KeyEvent): Boolean {
        val controller=ControllerInput.recognizes(event.source,event.device?.sources?:0)
        if(inGame && controller && settings.captureKey(event))return true
        if (!inGame || !settings.inputActive) return super.dispatchKeyEvent(event)
        if(controller){
            if(event.action==KeyEvent.ACTION_DOWN)useController()
            val button=PadControl.fromKey(event.keyCode)
            if(button!=null){
                routePad("key:"+event.deviceId+":"+event.keyCode,if(event.action==KeyEvent.ACTION_DOWN)setOf(button)else emptySet())
                return true
            }
        }
        if (KeyboardBindings.recognizes(event.source, event.device?.sources ?: 0) &&
            event.keyCode in settings.keyboard.bindings.values &&
            (event.action == KeyEvent.ACTION_DOWN || event.action == KeyEvent.ACTION_UP)) {
            routeActions("keyboard", settings.keyboard.update(event.deviceId, event.keyCode,
                event.action == KeyEvent.ACTION_DOWN))
            return true
        }
        return super.dispatchKeyEvent(event)
    }
    override fun onGenericMotionEvent(event: MotionEvent): Boolean {
        if(inGame && ControllerInput.recognizes(event.source,event.device?.sources?:0) && event.action==MotionEvent.ACTION_MOVE){
            if(settings.captureMotion(event))return true
            if(settings.inputActive){
                val held=PadControl.axes{event.getAxisValue(it)}
                if(held.isNotEmpty() || listOf(MotionEvent.AXIS_X,MotionEvent.AXIS_Y,MotionEvent.AXIS_Z,MotionEvent.AXIS_RZ,MotionEvent.AXIS_LTRIGGER,MotionEvent.AXIS_RTRIGGER).any{kotlin.math.abs(event.getAxisValue(it))>0.25f})useController()
                routePad("axes:"+event.deviceId,held)
                return true
            }
        }
        return super.onGenericMotionEvent(event)
    }
}

@Composable
private fun MainScreen(settings: GameSettings, input: GameInput, setInGame: (Boolean)->Unit) {
    val context=LocalContext.current
    val scope=rememberCoroutineScope()
    var playing by remember { mutableStateOf(false) }
    var busy by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf<String?>(NativeBridge.loadError) }
    var status by remember { mutableStateOf("Select your unmodified FFTA USA or Europe ROM to begin.") }
    val rom=remember { File(context.filesDir,"ffta.gba") }
    val locations=remember { RomFolderLocation(context) }
    val benchmark=remember { GameBenchmark.enabled(context) }
    var folderSelected by remember {mutableStateOf(locations.selected && !benchmark)}
    var activeSave by remember {mutableStateOf(File(context.filesDir,if(benchmark)"benchmark.sav" else "ffta.sav"))}
    var pendingFolder by rememberSaveable {mutableStateOf<String?>(null)}
    var folderConflicts by remember {mutableStateOf<List<String>>(emptyList())}
    fun saveFor(file:File):Pair<File,Boolean> = if(benchmark) File(context.filesDir,"benchmark.sav") to false
        else locations.layout(file).save to locations.selected
    val startup=remember{StartupState(context)}
    val initialRoute=remember {
        val start=System.nanoTime()
        val ready=startup.ready
        val present=rom.isFile
        val route=StartupPolicy.route(ready,present,NativeBridge.loadError!=null,startup.recorded,GameBenchmark.enabled(context))
        if(BuildConfig.DEBUG)android.util.Log.d("FFTAStartup","route=$route ready=$ready rom=$present check_ms=${(System.nanoTime()-start)/1e6}")
        route
    }
    var available by remember { mutableStateOf(rom.isFile) }
    var mustSelectRom by remember { mutableStateOf(false) }
    var switchingRom by remember { mutableStateOf(false) }
    var loading by remember {mutableStateOf(initialRoute==StartupRoute.LOADING)}
    var importPage by rememberSaveable {mutableStateOf<String?>(null)}
    var importKind by rememberSaveable {mutableStateOf("")}
    var importSlot by rememberSaveable {mutableIntStateOf(1)}
    var importMask by rememberSaveable {mutableIntStateOf(0)}
    var importOverwrite by rememberSaveable {mutableStateOf(false)}
    // Loading and gameplay share one orientation owner. A screen-specific
    // onDispose must not restore portrait between these two compositions.
    val useLandscape=loading || playing
    DisposableEffect(useLandscape) {
        val activity=context as AppCompatActivity
        val previous=activity.requestedOrientation
        if(useLandscape)activity.requestedOrientation=ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE
        onDispose {if(useLandscape)activity.requestedOrientation=previous}
    }

    LaunchedEffect(Unit) {
        if(loading) {
            busy=true
            try {
                val loadedSave=withContext(Dispatchers.Default){
                    val (save,direct)=saveFor(rom)
                    if(!NativeBridge.romVerified)NativeBridge.load(rom,save,direct)
                    if(!NativeBridge.compiled)NativeBridge.prepare()
                    startup.setReady(true)
                    save
                }
                activeSave=loadedSave
                playing=true
            }catch(failure:Throwable){
                withContext(Dispatchers.IO){runCatching{startup.setReady(false)}}
                error=failure.message
            }
            finally{busy=false;loading=false}
        } else if(available && NativeBridge.loadError==null) {
            busy=true
            try {
                val loadedSave=withContext(Dispatchers.IO) {
                    val (save,direct)=saveFor(rom)
                    if(!NativeBridge.romVerified)NativeBridge.load(rom,save,direct)
                    save
                }
                activeSave=loadedSave
                status="ROM verified. Ready to play or import saves."
            } catch(failure:Throwable) {error=failure.message}
            finally {busy=false}
        } else {
            withContext(Dispatchers.IO){runCatching{startup.setReady(false)}}
        }
    }
    val picker=rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        if(uri!=null) {
            busy=true;error=null
            scope.launch {
                try {
                    val loadedSave=withContext(Dispatchers.IO) {
                        val temp=File(context.filesDir,"import.gba")
                        try {
                            context.contentResolver.openInputStream(uri)?.use { source ->
                                temp.outputStream().use { target ->
                                    val block=ByteArray(65536);var total=0L
                                    while(true) { val n=source.read(block);if(n<0)break
                                        total+=n;require(total<=32L*1024*1024){"File is larger than a GBA ROM"};target.write(block,0,n) }
                                }
                            } ?: throw IllegalStateException("Cannot read the selected document")
                            if(NativeBridge.romVerified)check(NativeBridge.gbaSave()==1){NativeBridge.gbaStatus()}
                            val (save,direct)=saveFor(temp)
                            NativeBridge.load(temp,save,direct)
                            temp.copyTo(rom,overwrite=true)
                            startup.setReady(false)
                            save
                        } finally { temp.delete() }
                    }
                    activeSave=loadedSave;mustSelectRom=false
                    available=true;status="ROM verified. Ready to compile on this device."
                } catch(failure: Throwable) { error=failure.message }
                finally { busy=false }
            }
        }
    }
    val previousSavePicker=rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        if(uri!=null) {
            val kind=importKind;val slot=importSlot;val overwrite=importOverwrite
            busy=true;error=null
            scope.launch {
                val result=runCatching {
                    withContext(Dispatchers.IO) {
                        check(NativeBridge.romVerified){"Select a verified ROM before importing"}
                        if(kind=="cartridge") {
                            val bytes=readSaveImport(context,uri,128*1024)
                            check(NativeBridge.gbaImportCartridge(bytes,overwrite)==1){NativeBridge.gbaStatus()}
                        } else {
                            check(kind=="state"){"Choose a save type again"}
                            val bytes=readSaveImport(context,uri,64*1024*1024+48+240*160*4+36+256*1024)
                            check(NativeBridge.gbaImportState(slot,bytes,overwrite)==1){NativeBridge.gbaStatus()}
                        }
                    }
                }
                busy=false
                result.onSuccess {
                    status=if(kind=="cartridge")"Cartridge save imported. The previous save was backed up if present."
                        else "Save state imported into slot $slot. Load it from the game's Save states menu."
                }.onFailure {error=it.message ?: it.toString()}
            }
        }
    }
    fun selectFolder(uri:Uri,keepExisting:Boolean=false) {
        busy=true;error=null
        scope.launch {
            val result=runCatching {
                withContext(Dispatchers.IO) {
                    check(rom.isFile){"Select a ROM first"}
                    if(NativeBridge.romVerified)check(NativeBridge.gbaSave()==1){NativeBridge.gbaStatus()}
                    val source=locations.sourceLayout(rom)
                    val (destination,copied)=locations.select(uri,rom,source,keepExisting)
                    NativeBridge.load(rom,destination.save,true)
                    destination to copied
                }
            }
            busy=false
            result.onSuccess {(destination,copied)->
                folderSelected=true;activeSave=destination.save;pendingFolder=null
                status="ROM folder selected. $copied save file(s) copied; previous files were kept."
            }
                .onFailure {failure ->
                    folderSelected=locations.selected
                    if(failure is SaveFolderConflict) {
                        pendingFolder=uri.toString();folderConflicts=failure.names;importPage="folder_conflict"
                    } else error=failure.message ?: failure.toString()
                }
        }
    }
    val folderPicker=rememberLauncherForActivityResult(ActivityResultContracts.OpenDocumentTree()) { uri ->
        if(uri!=null)selectFolder(uri)
    }
    val fileAccessSettings=rememberLauncherForActivityResult(ActivityResultContracts.StartActivityForResult()) {
        if(Build.VERSION.SDK_INT>=30 && Environment.isExternalStorageManager())folderPicker.launch(null)
        else error="All-files access is needed for direct saves in the ROM folder."
    }
    LaunchedEffect(busy) {
        while(busy) {
            if(NativeBridge.loadError==null) {
                status=NativeBridge.gbaStatus()
                withContext(Dispatchers.IO) { File(context.filesDir,"last-stage.txt").writeText(status) }
            }
            delay(250)
        }
    }
    LaunchedEffect(playing,switchingRom) { setInGame(playing&&!switchingRom) }
    if(loading) {
        LoadingScreen()
    } else if(playing&&!switchingRom) {
        GameScreen(settings,input,onSwitchRom={
            if(NativeBridge.gbaSave()!=1) {
                false
            } else {
                startup.setReady(false)
                mustSelectRom=true
                status="Select an unmodified FFTA USA or Europe ROM to continue."
                switchingRom=true
                true
            }
        })
    } else {
        Box(Modifier.fillMaxSize().background(Forest).safeDrawingPadding(),contentAlignment=Alignment.Center) {
            Column(Modifier.widthIn(max=540.dp).fillMaxWidth().padding(20.dp)
                .background(Paper,RoundedCornerShape(20.dp)).border(1.dp,Gold,RoundedCornerShape(20.dp))
                .padding(24.dp).scrollWithIndicator(),verticalArrangement=Arrangement.spacedBy(16.dp)) {
                Text("FFTA DE-ReBuild",fontFamily=FontFamily.Serif,fontWeight=FontWeight.Bold,fontSize=32.sp,color=Ink)
                Text("ANDROID PREVIEW",color=Gold,letterSpacing=3.sp,fontSize=11.sp)
                Text(previewBuildLabel(),fontSize=12.sp,color=Ink.copy(alpha=0.75f))
                HorizontalDivider(color=Gold)
                Text("Your adventure, a wider view.",fontFamily=FontFamily.Serif,fontSize=20.sp)
                Text("Select your own unmodified FFTA USA or Europe ROM. The game is compiled locally; your ROM stays on this device.")
                Button(onClick={picker.launch(arrayOf("*/*"))},enabled=!busy&&NativeBridge.loadError==null,
                    modifier=Modifier.fillMaxWidth()) { Text(if(available)"Change ROM" else "Select ROM") }
                OutlinedButton(onClick={
                    if(Build.VERSION.SDK_INT<30)error="ROM-folder saves require Android 11 or newer."
                    else if(Environment.isExternalStorageManager())folderPicker.launch(null)
                    else {
                        val intent=Intent(Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION,Uri.parse("package:${context.packageName}"))
                        runCatching{fileAccessSettings.launch(intent)}.recoverCatching {
                            fileAccessSettings.launch(Intent(Settings.ACTION_MANAGE_ALL_FILES_ACCESS_PERMISSION))
                        }.onFailure {
                            error="Cannot open Android's all-files access settings."
                        }
                    }
                },enabled=available&&!busy&&NativeBridge.loadError==null&&!benchmark,
                    modifier=Modifier.fillMaxWidth()){Text(if(folderSelected)"Change ROM save folder" else "Use ROM folder for saves")}
                if(!folderSelected && !benchmark)Text("Android 11 or newer: select the local ROM folder and allow all-files access for direct saves.",fontSize=12.sp)
                if(folderSelected) {
                    Text("Save folder: ${activeSave.parent ?: "unavailable"}",fontSize=12.sp)
                    TextButton(onClick={importPage="private_saves"},enabled=!busy){Text("Use original private saves")}
                }
                OutlinedButton(onClick={importPage="kind"},
                    enabled=available&&!mustSelectRom&&!busy&&NativeBridge.romVerified&&NativeBridge.loadError==null,
                    modifier=Modifier.fillMaxWidth()) {Text("Import previous saves")}
                if(!NativeBridge.romVerified || mustSelectRom) {
                    Text("Select your ROM first to import a cartridge save or save state.",fontSize=12.sp)
                }
                Button(enabled=available&&!mustSelectRom&&!busy&&NativeBridge.loadError==null,onClick={
                    busy=true;loading=true;error=null
                    scope.launch {
                        try {
                            val loadedSave=withContext(Dispatchers.Default) {
                                val (save,direct)=saveFor(rom)
                                if(!NativeBridge.romVerified)NativeBridge.load(rom,save,direct)
                                if(!NativeBridge.compiled)NativeBridge.prepare()
                                startup.setReady(true)
                                save
                            }
                            activeSave=loadedSave
                            playing=true
                            switchingRom=false
                        } catch(failure: Throwable) {
                            withContext(Dispatchers.IO){runCatching{startup.setReady(false)}}
                            error=failure.message
                        }
                        finally{busy=false;loading=false}
                    }
                },modifier=Modifier.fillMaxWidth()) {Text(if(NativeBridge.compiled)"Continue game" else "Play")}
                if(busy)LinearProgressIndicator(Modifier.fillMaxWidth())
                Text(status,fontSize=13.sp)
                error?.let {Text(it,color=Color(0xFF9B2929),fontSize=13.sp)}
                Text("A project by Jorge Rios",fontSize=12.sp,color=Ink.copy(alpha=0.6f))
            }
            when(importPage) {
                "kind" -> AlertDialog(onDismissRequest={importPage=null},title={Text("Import previous saves")},
                    text={Column(verticalArrangement=Arrangement.spacedBy(10.dp)) {
                        Text("Choose a file exported from the previous app or copied to this device. Android cannot read another app's private files directly.")
                        Text("Use a save for the selected ROM. Cartridge saves do not identify their game; save states are checked against the ROM.",fontSize=13.sp)
                        OutlinedButton(onClick={
                            importKind="cartridge";importOverwrite=false
                            if(activeSave.isFile)importPage="confirm_cartridge" else {importPage=null;previousSavePicker.launch(arrayOf("*/*"))}
                        },modifier=Modifier.fillMaxWidth()){Text("Cartridge save (.sav)")}
                        OutlinedButton(onClick={
                            val mask=NativeBridge.gbaStateSlots()
                            if(mask<0){error=NativeBridge.gbaStatus();importPage=null}
                            else {importKind="state";importMask=mask;importPage="slots"}
                        },modifier=Modifier.fillMaxWidth()){Text("Save state (.ffstate)")}
                    }},confirmButton={TextButton(onClick={importPage=null}){Text("Cancel")}})
                "slots" -> AlertDialog(onDismissRequest={importPage=null},title={Text("Choose a save-state slot")},
                    text={Column(verticalArrangement=Arrangement.spacedBy(6.dp)) {
                        Text("A dot marks an occupied slot. Import one file at a time.")
                        for(row in 0..2) Row(Modifier.fillMaxWidth(),horizontalArrangement=Arrangement.spacedBy(6.dp)) {
                            for(column in 1..3) {
                                val slot=row*3+column;val occupied=importMask and (1 shl (slot-1))!=0
                                OutlinedButton(onClick={
                                    importSlot=slot;importOverwrite=false
                                    if(occupied)importPage="confirm_state" else {importPage=null;previousSavePicker.launch(arrayOf("*/*"))}
                                },modifier=Modifier.weight(1f)){Text("$slot${if(occupied)" •" else ""}")}
                            }
                        }
                    }},confirmButton={TextButton(onClick={importPage=null}){Text("Cancel")}})
                "confirm_cartridge" -> AlertDialog(onDismissRequest={importPage=null},title={Text("Replace cartridge save?")},
                    text={Text("The current save will be backed up on this device before replacement. Choose the matching .sav file next.")},
                    confirmButton={TextButton(onClick={importOverwrite=true;importPage=null;previousSavePicker.launch(arrayOf("*/*"))}){Text("Replace and choose file")}},
                    dismissButton={TextButton(onClick={importPage=null}){Text("Cancel")}})
                "confirm_state" -> AlertDialog(onDismissRequest={importPage=null},title={Text("Replace slot $importSlot?")},
                    text={Text("The current state will be backed up on this device before replacement. Choose the matching save-state file next.")},
                    confirmButton={TextButton(onClick={importOverwrite=true;importPage=null;previousSavePicker.launch(arrayOf("*/*"))}){Text("Replace and choose file")}},
                    dismissButton={TextButton(onClick={importPage=null}){Text("Cancel")}})
                "folder_conflict" -> AlertDialog(onDismissRequest={importPage=null;pendingFolder=null},title={Text("Different saves already exist")},
                    text={Text("The selected folder contains different files: ${folderConflicts.joinToString()}. Use those files? Current saves remain in their original location; missing files will be copied.")},
                    confirmButton={TextButton(onClick={val uri=pendingFolder;importPage=null;if(uri!=null)selectFolder(Uri.parse(uri),true)}){Text("Use folder saves")}},
                    dismissButton={TextButton(onClick={importPage=null;pendingFolder=null}){Text("Cancel")}})
                "private_saves" -> AlertDialog(onDismissRequest={importPage=null},title={Text("Use original private saves?")},
                    text={Text("This switches to the app's earlier private saves. They may contain older progress; your ROM-folder saves will remain in place.")},
                    confirmButton={TextButton(onClick={
                        importPage=null;busy=true;error=null
                        scope.launch {
                            val result=runCatching {withContext(Dispatchers.IO) {
                                if(NativeBridge.romVerified)check(NativeBridge.gbaSave()==1){NativeBridge.gbaStatus()}
                                check(locations.usePrivate()){ "Cannot change the save location" }
                                val privateSave=locations.privateLayout(rom).save
                                NativeBridge.load(rom,privateSave,false)
                                privateSave
                            }}
                            busy=false
                            folderSelected=locations.selected
                            result.onSuccess{activeSave=it;status="Using the app's original private saves."}.onFailure{error=it.message ?: it.toString()}
                        }
                    }){Text("Use private saves")}},dismissButton={TextButton(onClick={importPage=null}){Text("Cancel")}})
            }
        }
    }
}


@Composable
private fun LoadingScreen() {
    Box(Modifier.fillMaxSize().background(Forest).safeDrawingPadding(),contentAlignment=Alignment.Center) {
        Column(Modifier.widthIn(max=360.dp).fillMaxWidth().padding(24.dp)
            .background(Paper,RoundedCornerShape(20.dp))
            .border(1.dp,Gold,RoundedCornerShape(20.dp)).padding(28.dp),
            horizontalAlignment=Alignment.CenterHorizontally,verticalArrangement=Arrangement.spacedBy(18.dp)) {
            Image(painterResource(R.drawable.de_rebuild_logo),contentDescription=null,modifier=Modifier.size(112.dp))
            Text("FFTA DE-ReBuild",fontFamily=FontFamily.Serif,fontWeight=FontWeight.Bold,fontSize=28.sp,color=Ink)
            Text(previewBuildLabel(),fontSize=12.sp,color=Ink.copy(alpha=0.75f))
            HorizontalDivider(color=Gold.copy(alpha=0.65f))
            Text("LOADING",color=Gold,letterSpacing=3.sp,fontSize=11.sp)
            LinearProgressIndicator(modifier=Modifier.fillMaxWidth().height(3.dp),color=Gold,trackColor=Ink.copy(alpha=0.1f))
            Text("Your adventure awaits.",fontFamily=FontFamily.Serif,fontSize=16.sp,color=Ink.copy(alpha=0.7f))
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun GameScreen(settings:GameSettings,input:GameInput,onSwitchRom:()->Boolean) {
    val context=LocalContext.current
    val scope=rememberCoroutineScope()
    val activity=context as AppCompatActivity
    val lifecycle=activity.lifecycle
    var surface by remember {mutableStateOf<GameSurface?>(null)}
    var paused by remember {mutableStateOf(false)}
    var editingTouch by remember {mutableStateOf(false)}
    var originalTouch by remember {mutableStateOf<Map<TouchControl,TouchPlacement>>(emptyMap())}
    var originalVibration by remember {mutableStateOf(false)}
    var failure by remember {mutableStateOf<String?>(null)}
    var switchRomError by remember {mutableStateOf<String?>(null)}
    var restartError by remember {mutableStateOf<String?>(null)}
    var exitError by remember {mutableStateOf<String?>(null)}
    var confirmExit by remember {mutableStateOf(false)}
    var backupError by remember {mutableStateOf<String?>(null)}
    var backupChoices by remember {mutableStateOf<List<SaveBackupChoice>>(emptyList())}
    var selectedBackup by remember {mutableStateOf<SaveBackupChoice?>(null)}
    var restarting by remember {mutableStateOf(false)}
    var stateMask by remember {mutableIntStateOf(0)}
    var stateSlot by remember {mutableIntStateOf(1)}
    var stateImportOverwrite by remember {mutableStateOf(false)}
    var stateError by remember {mutableStateOf<String?>(null)}
    var stateMessage by remember {mutableStateOf<String?>(null)}
    var page by remember {mutableStateOf("main")}
    var fpsRates by remember {mutableStateOf<FpsRates?>(null)}
    val stateImportPicker=rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        if(uri!=null) {
            restarting=true;stateError=null;stateMessage=null
            val slot=stateSlot;val overwrite=stateImportOverwrite
            scope.launch {
                val result=runCatching {
                    withContext(Dispatchers.IO) {
                        val bytes=context.contentResolver.openInputStream(uri)?.use { source ->
                            val output=java.io.ByteArrayOutputStream()
                            val buffer=ByteArray(8192);var total=0
                            val limit=64*1024*1024+48+240*160*4+36+256*1024
                            while(true) {
                                val count=source.read(buffer);if(count<0)break
                                total+=count;require(total<=limit){"Save-state file is too large"}
                                output.write(buffer,0,count)
                            }
                            output.toByteArray()
                        } ?: error("Cannot open the selected file")
                        check(NativeBridge.gbaImportState(slot,bytes,overwrite)==1){NativeBridge.gbaStatus()}
                        val mask=NativeBridge.gbaStateSlots();check(mask>=0){NativeBridge.gbaStatus()};mask
                    }
                }
                restarting=false
                result.onSuccess{stateMask=it;page="states";stateMessage="State imported into slot $slot."}
                    .onFailure{stateError=it.message ?: it.toString()}
            }
        }
    }
    val stateExportPicker=rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument("application/octet-stream")) { uri ->
        if(uri!=null) {
            restarting=true;stateError=null;stateMessage=null
            val slot=stateSlot
            scope.launch {
                val result=runCatching {
                    withContext(Dispatchers.IO) {
                        val bytes=checkNotNull(NativeBridge.gbaExportState(slot)){NativeBridge.gbaStatus()}
                        context.contentResolver.openOutputStream(uri,"wt")?.use{it.write(bytes)}
                            ?: error("Cannot write the selected file")
                    }
                }
                restarting=false
                result.onSuccess{stateMessage="State exported from slot $slot."}
                    .onFailure{stateError=it.message ?: it.toString()}
            }
        }
    }
    fun stateAction(action:Int, overwrite:Boolean=false) {
        restarting=true;stateError=null;stateMessage=null
        surface?.gamePaused=true
        input.clear();settings.clearPhysical()
        surface?.clearPendingTouches()
        scope.launch {
            val result=runCatching {
                val gameSurface=checkNotNull(surface){"Game display is unavailable"}
                withTimeout(5000){while(!gameSurface.pauseAcknowledged)delay(10)}
                withContext(Dispatchers.IO) {
                    check(NativeBridge.gbaStateAction(action,stateSlot,overwrite)==1){NativeBridge.gbaStatus()}
                    if(action==2) {
                        val mask=NativeBridge.gbaStateSlots()
                        check(mask>=0){NativeBridge.gbaStatus()}
                        mask
                    } else 0
                }
            }
            restarting=false
            result.onSuccess {
                if(action==2) {
                    stateMask=it;page="states";stateMessage="Last state operation undone."
                } else {
                    page="main";paused=false
                }
            }.onFailure {stateError=it.message ?: it.toString()}
        }
    }
    // Snapshot reads must happen during composition, not only inside SideEffect.
    val request=ViewRequest(settings.aspect,settings.zoom)
    val speed=if(settings.fastForward!=settings.holdFast)settings.multiplier else 1
    val audioMode=settings.audioMode
    val sound=settings.sound
    val volume=settings.volume
    val brightness=settings.brightness
    val screenColors=ScreenColors(settings.screenProfile,settings.screenDarken)
    val gridStrength=if(settings.gridStrength<0f)defaultGridStrength(settings.screenProfile) else settings.gridStrength
    val scalingMode=settings.scalingMode
    val touchClicks=settings.touch.experimentalClicks
    val bubbleSize=settings.bubbleSize
    val bubbleLength=settings.bubbleLength
    LaunchedEffect(settings.pauseRequest){
        if(settings.pauseRequest>0){paused=true;page="main";input.clear();settings.clearPhysical()}
    }
    LaunchedEffect(surface,settings.fpsDisplay,paused,editingTouch) {
        fpsRates=null
        if(settings.fpsDisplay!=FpsDisplay.OFF && !paused && !editingTouch) {
            while(true) { fpsRates=surface?.fpsRates; delay(500) }
        }
    }
    BackHandler {
        if(restarting){
            return@BackHandler
        } else if(editingTouch){
            settings.touch.layout.restore(originalTouch);settings.touch.vibration=originalVibration;editingTouch=false
        }else if(confirmExit) {
            confirmExit=false
        }else paused=!paused
        input.clear();settings.clearPhysical()
    }
    DisposableEffect(Unit) {
        val oldCutout=if(android.os.Build.VERSION.SDK_INT>=28)activity.window.attributes.layoutInDisplayCutoutMode else 0
        if(android.os.Build.VERSION.SDK_INT>=28)activity.window.attributes=activity.window.attributes.apply{
            layoutInDisplayCutoutMode=android.view.WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES
        }
        activity.window.addFlags(android.view.WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        WindowCompat.setDecorFitsSystemWindows(activity.window,false)
        val bars=WindowInsetsControllerCompat(activity.window,activity.window.decorView)
        bars.hide(WindowInsetsCompat.Type.systemBars())
        bars.systemBarsBehavior=WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
        onDispose {
            input.clear();settings.clearPhysical();settings.inputActive=false;settings.save()
            activity.window.clearFlags(android.view.WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
            WindowCompat.setDecorFitsSystemWindows(activity.window,true)
            bars.show(WindowInsetsCompat.Type.systemBars())
            if(android.os.Build.VERSION.SDK_INT>=28)activity.window.attributes=activity.window.attributes.apply{layoutInDisplayCutoutMode=oldCutout}
        }
    }
    DisposableEffect(surface,lifecycle) {
        val view=surface
        val observer=LifecycleEventObserver {_,event->
            if(event==Lifecycle.Event.ON_PAUSE){view?.appActive=false;input.clear();view?.onPause()}
            if(event==Lifecycle.Event.ON_RESUME){view?.onResume();view?.appActive=true}
        }
        view?.appActive=lifecycle.currentState.isAtLeast(Lifecycle.State.RESUMED)
        lifecycle.addObserver(observer)
        onDispose{lifecycle.removeObserver(observer)}
    }
    SideEffect {
        settings.inputActive = !paused && !editingTouch && failure==null
        if(!settings.inputActive){settings.clearPhysical()}
        surface?.gamePaused=paused||editingTouch||failure!=null
        surface?.viewRequest=request
        surface?.speed=speed
        surface?.audioMode=audioMode
        surface?.soundEnabled=sound
        surface?.volume=volume
        surface?.brightness=brightness
        surface?.screenColors=screenColors
        surface?.gridStrength=gridStrength
        surface?.scalingMode=scalingMode
        surface?.experimentalClicks=touchClicks
        surface?.bubbleSize=bubbleSize
        surface?.bubbleLength=bubbleLength
    }
    Box(Modifier.fillMaxSize().background(Color.Black)) {
        AndroidView(factory={ctx->GameSurface(ctx){error->
            activity.runOnUiThread{failure=error;paused=true}
        }.also{surface=it;it.inputSource=input.buttons}},modifier=Modifier.fillMaxSize())
        if((settings.touchVisible&&!paused)||editingTouch)TouchOverlay(settings,input,editingTouch,
            onPause={paused=true;page="main";input.clear();settings.clearPhysical()},
            onSave={settings.touch.save();editingTouch=false},
            onCancel={settings.touch.layout.restore(originalTouch);settings.touch.vibration=originalVibration;editingTouch=false})
        if(settings.fpsDisplay!=FpsDisplay.OFF && !paused && !editingTouch) {
            val rates=fpsRates
            val emulated=rates?.let{"%.1f".format(java.util.Locale.ROOT,it.emulated)}?:"--"
            val drawn=rates?.let{"%.1f".format(java.util.Locale.ROOT,it.drawn)}?:"--"
            val label=when(settings.fpsDisplay) {
                FpsDisplay.EMULATED->"FPS emulated: $emulated"
                FpsDisplay.DRAWN->"FPS GL draws: $drawn"
                FpsDisplay.BOTH->"FPS emulated: $emulated\nFPS GL draws: $drawn"
                FpsDisplay.OFF->""
            }
            Text(label,Modifier.align(Alignment.TopStart).padding(8.dp)
                .background(Color.Black.copy(alpha=.7f),RoundedCornerShape(4.dp)).padding(6.dp),
                color=Color.White,fontSize=12.sp)
        }
        if(paused&&!editingTouch) {
            Dialog(onDismissRequest={if(failure==null&&!restarting)paused=false},properties=DialogProperties(usePlatformDefaultWidth=false)) {
                Column(Modifier.widthIn(max=490.dp).fillMaxWidth(0.9f)
                    .heightIn(max=(LocalConfiguration.current.screenHeightDp-28).dp)
                    .background(Paper.copy(alpha=1f-settings.menuTransparency),RoundedCornerShape(18.dp)).border(1.dp,Gold,RoundedCornerShape(18.dp))
                    .padding(20.dp).scrollWithIndicator(),verticalArrangement=Arrangement.spacedBy(8.dp)) {
                    Text(when(page){"main"->"FFTA DE-ReBuild";"rom"->"Switch ROM";else->page.replaceFirstChar{it.uppercase()}},fontFamily=FontFamily.Serif,fontSize=26.sp,fontWeight=FontWeight.Bold,color=Ink)
                    Text(previewBuildLabel(),fontSize=12.sp,color=Ink.copy(alpha=0.75f))
                    Text("PAUSED",letterSpacing=3.sp,fontSize=10.sp,color=Gold)
                    HorizontalDivider(color=Gold)
                    failure?.let{Text(it,color=Color(0xFF9B2929),fontSize=12.sp)}
                    switchRomError?.let{Text("Could not save before switching: $it",color=Color(0xFF9B2929),fontSize=12.sp)}
                    restartError?.let{Text("Could not restart: $it",color=Color(0xFF9B2929),fontSize=12.sp)}
                    backupError?.let{Text("Backup: $it",color=Color(0xFF9B2929),fontSize=12.sp)}
                    stateError?.let{Text("Save state: $it",color=Color(0xFF9B2929),fontSize=12.sp)}
                    stateMessage?.let{Text(it,color=Ink,fontSize=12.sp)}
                    when(page) {
                        "main"->{
                            MenuButton("Resume",failure==null){paused=false}
                            MenuButton("Save states",failure==null&&!restarting){
                                page="states";stateError=null;stateMessage=null;restarting=true
                                scope.launch {
                                    val result=runCatching {withContext(Dispatchers.IO){
                                        val mask=NativeBridge.gbaStateSlots();check(mask>=0){NativeBridge.gbaStatus()};mask
                                    }}
                                    restarting=false
                                    result.onSuccess{stateMask=it}.onFailure{stateError=it.message ?: it.toString()}
                                }
                            }
                            MenuButton("Save backups",failure==null){
                                page="backups";backupError=null;backupChoices=emptyList();restarting=true
                                scope.launch {
                                    val result=runCatching {withContext(Dispatchers.IO){parseSaveBackupChoices(NativeBridge.gbaBackupChoices())}}
                                    restarting=false
                                    result.onSuccess{backupChoices=it}.onFailure{backupError=it.message ?: it.toString()}
                                }
                            }
                            MenuButton("Video & zoom"){page="video"}
                            MenuButton("Fast forward"){page="fast forward"}
                            MenuButton("Text bubbles"){page="text bubbles"}
                            MenuButton("Audio"){page="audio"}
                            MenuButton("Input"){page="input"}
                            MenuButton("Restart ROM",failure==null){restartError=null;page="restart"}
                            MenuButton("Switch ROM"){
                                switchRomError=null
                                if(!onSwitchRom()) switchRomError=NativeBridge.gbaStatus()
                            }
                            MenuButton("Exit Game",!restarting){exitError=null;confirmExit=true}
                        }
                        "restart"->{
                            Text("Restart the game? Progress not saved in the game will be lost.")
                            MenuButton(if(restarting)"Restarting..." else "Restart ROM",!restarting){
                                restarting=true;restartError=null
                                surface?.gamePaused=true
                                input.clear();settings.clearPhysical()
                                surface?.clearPendingTouches()
                                scope.launch {
                                    val error=runCatching {
                                        val gameSurface=checkNotNull(surface){"Game display is unavailable"}
                                        withTimeout(5000) {
                                            while(!gameSurface.pauseAcknowledged)delay(10)
                                        }
                                        withContext(Dispatchers.IO) {
                                            check(NativeBridge.gbaRestart()==1){NativeBridge.gbaStatus()}
                                        }
                                    }.exceptionOrNull()?.let{it.message ?: it.toString()}
                                    restarting=false
                                    if(error==null){page="main";paused=false}
                                    else restartError=error
                                }
                            }
                        }
                        "states"->{
                            Text("Choose a slot. States include the current game and cartridge memory.")
                            if(restarting)Text("Working...")
                            (1..9).forEach { slot ->
                                val occupied=(stateMask and (1 shl (slot-1)))!=0
                                MenuButton("Slot $slot: ${if(occupied) "Saved" else "Empty"}",!restarting){
                                    stateSlot=slot;stateError=null;stateMessage=null;page="state slot"
                                }
                            }
                            MenuButton("Undo last save or load",!restarting){stateAction(2)}
                        }
                        "state slot"->{
                            val occupied=(stateMask and (1 shl (stateSlot-1)))!=0
                            Text("Slot $stateSlot: ${if(occupied) "Saved" else "Empty"}")
                            MenuButton("Save state",!restarting){
                                if(occupied)page="overwrite state" else stateAction(0)
                            }
                            MenuButton("Load state",occupied&&!restarting){page="load state"}
                            MenuButton("Import state file",!restarting){
                                if(occupied)page="import state" else {stateImportOverwrite=false;stateImportPicker.launch(arrayOf("*/*"))}
                            }
                            MenuButton("Export state file",occupied&&!restarting){stateExportPicker.launch("slot-$stateSlot.ffstate")}
                        }
                        "import state"->{
                            Text("Replace the state in slot $stateSlot with an imported file?")
                            MenuButton("Choose file",!restarting){stateImportOverwrite=true;stateImportPicker.launch(arrayOf("*/*"))}
                        }
                        "overwrite state"->{
                            Text("Replace the state in slot $stateSlot?")
                            MenuButton(if(restarting)"Saving..." else "Overwrite state",!restarting){stateAction(0,true)}
                        }
                        "load state"->{
                            Text("Load slot $stateSlot? Current progress and cartridge memory will be replaced; later autosaves may update the cartridge save. You can undo this load during this session.")
                            MenuButton(if(restarting)"Loading..." else "Load state",!restarting){stateAction(1)}
                        }
                        "backups"->{
                            Text("The two latest cartridge saves captured when the game was loaded.")
                            if(restarting)Text("Loading backups...")
                            if(!restarting && backupChoices.isEmpty() && backupError==null)Text("No backups yet.")
                            backupChoices.forEachIndexed { index,choice ->
                                MenuButton("Backup ${index+1}: ${if(choice.valid) "Ready" else "Damaged or incompatible"}",choice.valid&&!restarting){
                                    selectedBackup=choice;backupError=null;page="restore backup"
                                }
                            }
                        }
                        "restore backup"->{
                            Text("Restore this backup and restart the game? Current cartridge progress will be replaced.")
                            MenuButton(if(restarting)"Restoring..." else "Restore backup",!restarting&&selectedBackup!=null){
                                val choice=selectedBackup ?: return@MenuButton
                                restarting=true;backupError=null
                                surface?.gamePaused=true
                                input.clear();settings.clearPhysical()
                                surface?.clearPendingTouches()
                                scope.launch {
                                    val error=runCatching {
                                        val gameSurface=checkNotNull(surface){"Game display is unavailable"}
                                        withTimeout(5000){while(!gameSurface.pauseAcknowledged)delay(10)}
                                        withContext(Dispatchers.IO){check(NativeBridge.gbaRestoreBackup(choice.id)==1){NativeBridge.gbaStatus()}}
                                    }.exceptionOrNull()?.let{it.message ?: it.toString()}
                                    restarting=false
                                    if(error==null){selectedBackup=null;page="main";paused=false}
                                    else backupError=error
                                }
                            }
                        }
                        "video"->{
                            Text("Aspect ratio")
                            FlowRow(horizontalArrangement=Arrangement.spacedBy(6.dp)) {
                                AspectMode.entries.forEach{aspect->FilterChip(selected=settings.aspect==aspect,onClick={
                                    settings.aspect=aspect;settings.zoom=settings.zoom.coerceAtMost(ViewConfig.maxZoom(aspect));settings.save()
                                },label={Text(aspect.label)})}
                            }
                            Text("Zoom out: ${settings.zoom} / ${ViewConfig.maxZoom(settings.aspect)}")
                            Row(horizontalArrangement=Arrangement.spacedBy(10.dp)) {
                                OutlinedButton(onClick={settings.zoomBy(1)}){Text("- Show more")}
                                OutlinedButton(onClick={settings.zoomBy(-1)}){Text("+ Show less")}
                            }
                            val view=ViewConfig.create(settings.aspect,settings.zoom)
                            Text("Render: ${view.width} x ${view.height}",fontSize=12.sp)
                            Text("Screen")
                            FlowRow(horizontalArrangement=Arrangement.spacedBy(6.dp)) {
                                ScreenProfile.entries.forEach { profile ->
                                    FilterChip(settings.screenProfile==profile,{
                                        settings.screenProfile=profile;settings.save()
                                    },label={Text(profile.label)})
                                }
                            }
                            if(settings.screenProfile==ScreenProfile.UNLIT || settings.screenProfile==ScreenProfile.FRONTLIT) {
                                Row(verticalAlignment=Alignment.CenterVertically) {
                                    Switch(settings.screenDarken<0f,{
                                        settings.screenDarken=if(it)-1f else 0.5f;settings.save()
                                    })
                                    Text("Darken: ${if(settings.screenDarken<0f) "Auto" else "${(settings.screenDarken*100).toInt()}%"}")
                                }
                                if(settings.screenDarken>=0f) SettingsSlider(settings.screenDarken,{settings.screenDarken=it},
                                    steps=9,onValueChangeFinished={settings.save()})
                            }
                            Row(verticalAlignment=Alignment.CenterVertically) {
                                Switch(settings.gridStrength<0f,{
                                    settings.gridStrength=if(it)-1f else defaultGridStrength(settings.screenProfile);settings.save()
                                })
                                Text("Grid: ${if(settings.gridStrength<0f) "Auto" else "${(settings.gridStrength*100).toInt()}%"}")
                            }
                            if(settings.gridStrength>=0f) SettingsSlider(settings.gridStrength,{settings.gridStrength=it},
                                steps=9,onValueChangeFinished={settings.save()})
                            Text("Scaling")
                            FlowRow(horizontalArrangement=Arrangement.spacedBy(6.dp)) {
                                ScalingMode.entries.forEach { mode ->
                                    FilterChip(settings.scalingMode==mode,{
                                        settings.scalingMode=mode;settings.save()
                                    },label={Text(mode.label)})
                                }
                            }
                            if(settings.scalingMode==ScalingMode.EPX)Text("EPX disables the pixel grid.",fontSize=12.sp)
                            Text("Brightness: ${(settings.brightness*100).toInt()}%")
                            SettingsSlider(settings.brightness,{settings.brightness=it},valueRange=.5f..1.5f,
                                steps=9,onValueChangeFinished={settings.save()})
                            Text("FPS counter")
                            FlowRow(horizontalArrangement=Arrangement.spacedBy(6.dp)) {
                                FpsDisplay.entries.forEach { mode ->
                                    FilterChip(settings.fpsDisplay==mode,{settings.fpsDisplay=mode;settings.save()},
                                        label={Text(mode.label)})
                                }
                            }
                            Text("Menu transparency: ${(settings.menuTransparency*100).toInt()}%")
                            SettingsSlider(settings.menuTransparency,{settings.menuTransparency=it},
                                steps=9,onValueChangeFinished={settings.save()})
                        }
                        "fast forward"->{
                            Row(verticalAlignment=Alignment.CenterVertically){Switch(settings.fastForward,{settings.fastForward=it});Text("Always on")}
                            Row(horizontalArrangement=Arrangement.spacedBy(8.dp)) {listOf(2,4,8).forEach{speed->
                                FilterChip(settings.multiplier==speed,{settings.multiplier=speed;settings.save()},label={Text("${speed}x")})}}
                            Text("Audio mode")
                            FlowRow(horizontalArrangement=Arrangement.spacedBy(6.dp)) {
                                FastAudio.entries.forEach{mode->
                                    FilterChip(settings.audioMode==mode,{settings.audioMode=mode;settings.save()},label={Text(mode.label)})
                                }
                            }
                            Text(when(settings.audioMode){
                                FastAudio.NORMAL->"Audio plays at its normal speed while the game advances faster."
                                FastAudio.FAST->"Audio speeds up with the game."
                                FastAudio.SILENT->"No audio during fast forward."
                            },fontSize=13.sp)
                            Text("Controller: hold L3 to switch speed temporarily; press R3 to toggle.",fontSize=13.sp)
                        }
                        "audio"->{
                            Row(verticalAlignment=Alignment.CenterVertically){Switch(settings.sound,{settings.sound=it;settings.save()});Text("Game audio")}
                            Text("Volume: ${(settings.volume*100).toInt()}%")
                            SettingsSlider(settings.volume,{settings.volume=it},onValueChangeFinished={settings.save()})
                        }
                        "input"->{
                            MenuButton("Touchscreen"){page="touchscreen"}
                            MenuButton("Gamepad"){page="gamepad"}
                            MenuButton("Keyboard"){page="keyboard"}
                        }
                        "text bubbles"->{
                            Text("Size: ${(settings.bubbleSize*100).toInt()}%")
                            SettingsSlider(settings.bubbleSize,{settings.bubbleSize=it},valueRange=.5f..2f,onValueChangeFinished={settings.save()})
                            Text("Length: ${(settings.bubbleLength*100).toInt()}%")
                            SettingsSlider(settings.bubbleLength,{settings.bubbleLength=it},valueRange=1f..2f,onValueChangeFinished={settings.save()})
                            MenuButton("Default"){settings.bubbleSize=1f;settings.bubbleLength=1f;settings.save()}
                        }
                        "touchscreen"->TouchscreenSettings(settings){
                            originalTouch=settings.touch.layout.snapshot();originalVibration=settings.touch.vibration
                            input.clear();settings.clearPhysical()
                            editingTouch=true
                        }
                        "gamepad"->GamepadSettings(settings)
                        "keyboard"->KeyboardSettings(settings)

                    }
                    if(page!="main")MenuButton("Back",!restarting){settings.save();page=when(page){"touchscreen","gamepad","keyboard"->"input";"restore backup"->"backups";"state slot"->"states";"overwrite state","load state","import state"->"state slot";else->"main"}}
                }
            }
        }
        if(confirmExit) {
            AlertDialog(
                onDismissRequest={if(!restarting)confirmExit=false},
                title={Text("Exit game?")},
                text={
                    Column {
                        Text("The current cartridge save will be written before the app closes.")
                        exitError?.let{Text("Could not save: $it",color=Color(0xFF9B2929))}
                    }
                },
                confirmButton={
                    TextButton(enabled=!restarting,onClick={
                        restarting=true;exitError=null
                        surface?.gamePaused=true
                        input.clear();settings.clearPhysical()
                        surface?.clearPendingTouches()
                        scope.launch {
                            val result=runCatching {
                                val gameSurface=checkNotNull(surface){"Game display is unavailable"}
                                withTimeout(5000){while(!gameSurface.pauseAcknowledged)delay(10)}
                                withContext(Dispatchers.IO) {
                                    check(NativeBridge.gbaSave()==1){NativeBridge.gbaStatus()}
                                }
                            }
                            restarting=false
                            result.onSuccess{activity.finishAndRemoveTask()}
                                .onFailure{exitError=it.message ?: it.toString()}
                        }
                    }) {Text(if(restarting)"Saving..." else "Exit")}
                },
                dismissButton={TextButton(enabled=!restarting,onClick={confirmExit=false}){Text("Cancel")}}
            )
        }
    }
}

@Composable
private fun MenuButton(label:String,enabled:Boolean=true,click:()->Unit) {
    OutlinedButton(onClick=click,enabled=enabled,modifier=Modifier.fillMaxWidth(),shape=RoundedCornerShape(8.dp)) {
        Text(label,Modifier.fillMaxWidth(),fontFamily=FontFamily.Serif,fontSize=17.sp)
    }
}

