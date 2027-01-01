#pragma once

typedef struct {
    WCHAR face[LF_FACESIZE];
    int points, highlight;
} Preferences;

static const Preferences pref_defaults={L"Cascadia Mono",11,1};
static Preferences prefs;
static WCHAR pref_file[MAX_PATH];
static void apply_style(HWND edit,int change_font);

#include "syntax.h"

// Derive shortcuts directly from the menu labels.
typedef struct { int id, chord; } PrefBinding;
static PrefBinding bindings[180];
static int binding_count;
enum { KeyCtrl=256, KeyShift=512, KeyAlt=1024 };

static int pref_chord(const WCHAR *s) {
    int mods=0;
    for (;;) {
        if (!_wcsnicmp(s,L"Ctrl+",5)) { mods|=KeyCtrl; s+=5; }
        else if (!_wcsnicmp(s,L"Shift+",6)) { mods|=KeyShift; s+=6; }
        else if (!_wcsnicmp(s,L"Alt+",4)) { mods|=KeyAlt; s+=4; }
        else break;
    }
    WCHAR c=*s;
    if (c>=L'a' && c<=L'z') c-=32;
    if (c==L'F' && s[1]>=L'1' && s[1]<=L'9') {
        WCHAR *last;
        long n=wcstol(s+1,&last,10);
        if (!*last && n<=24 && !(mods==KeyAlt && n==4)) return mods+(int)n+VK_F1-1;
    }
    if (!mods && !_wcsicmp(s,L"Del")) return VK_DELETE;
    if (!(mods&(KeyCtrl|KeyAlt))) return 0;
    if (c && !s[1] && ((c>=L'A' && c<=L'Z') || (c>=L'0' && c<=L'9'))) return mods+c;
    if (!_wcsicmp(s,L"Tab") && !(mods&KeyAlt)) return mods+VK_TAB;
    static const struct { WCHAR *name; int vk; } keys[]={
        {L"+",VK_OEM_PLUS},{L"-",VK_OEM_MINUS},{L",",VK_OEM_COMMA},{L".",VK_OEM_PERIOD},
        {L"Up",VK_UP},{L"Down",VK_DOWN},{L"Left",VK_LEFT},{L"Right",VK_RIGHT},
        {L"Space",VK_SPACE},{L"Enter",VK_RETURN},{L"/",VK_OEM_2},{L"[",VK_OEM_4},{L"]",VK_OEM_6}
    };
    for (int i=0;i<ARRAYSIZE(keys);++i) if (!_wcsicmp(s,keys[i].name)) return mods+keys[i].vk;
    return 0;
}

static void pref_collect(HMENU menu) {
    for (int i=0;i<GetMenuItemCount(menu);++i) {
        HMENU child=GetSubMenu(menu,i);
        if (child) { pref_collect(child); continue; }
        UINT id=GetMenuItemID(menu,i);
        if (!id || id==10 || (id>=200 && id<400) || binding_count>=ARRAYSIZE(bindings)) continue;
        WCHAR label[128];
        GetMenuStringW(menu,i,label,ARRAYSIZE(label),MF_BYPOSITION);
        WCHAR *key=wcschr(label,L'\t');
        int chord=key ? pref_chord(key+1) : 0;
        if (chord) bindings[binding_count++]=(PrefBinding){id,chord};
    }
}

static void preferences_init(void) {
    prefs=pref_defaults;
    binding_count=0;
    pref_file[0]=0;
    if (hidden) return;
    DWORD len=GetEnvironmentVariableW(L"TPAD_HOME",pref_file,ARRAYSIZE(pref_file));
    int home=len!=0;
    if (!home) len=GetEnvironmentVariableW(L"LOCALAPPDATA",pref_file,ARRAYSIZE(pref_file));
    if (!len || len+40>=ARRAYSIZE(pref_file)) { pref_file[0]=0; }
    else {
        wcscat_s(pref_file,ARRAYSIZE(pref_file),home ? L"\\preferences.ini" : L"\\tPad Blood\\preferences.ini");
        if (GetFileAttributesW(pref_file) != INVALID_FILE_ATTRIBUTES) {
            prefs.highlight=GetPrivateProfileIntW(L"Editor",L"Highlight",1,pref_file)!=0;
        }
    }
    pref_collect(menu_bar);
}

static int pref_command(int mods,int key) {
    if (key==VK_ADD) key=VK_OEM_PLUS;
    if (key==VK_SUBTRACT) key=VK_OEM_MINUS;
    if (key==VK_NUMPAD0) key=L'0';
    int chord=mods+key;
    for (int i=0;i<binding_count;++i) if (bindings[i].chord==chord) return bindings[i].id;
    if (chord>=KeyCtrl+'1' && chord<=KeyCtrl+'9') { int i=chord-KeyCtrl-'1'; return i==8 ? 999+count : i<count ? 1000+i : 0; }
    int alias=chord==KeyCtrl+'N'?1:chord==KeyCtrl+VK_F4?6:chord==KeyCtrl+KeyShift+'Z'?71:
              chord==KeyCtrl+KeyShift+VK_OEM_PLUS?30:0;
    return alias;
}

static int preferences_shortcut(MSG *msg) {
    if ((msg->message!=WM_KEYDOWN && msg->message!=WM_SYSKEYDOWN) ||
        (msg->hwnd!=frame && !IsChild(frame,msg->hwnd) && !(search_window && (msg->hwnd==search_window || IsChild(search_window,msg->hwnd))))) return 0;
    int mods=(GetKeyState(VK_CONTROL)<0?KeyCtrl:0)|(GetKeyState(VK_MENU)<0?KeyAlt:0)|
             (GetKeyState(VK_SHIFT)<0?KeyShift:0);
    if ((mods&KeyCtrl) && GetKeyState(VK_RMENU)<0) return 0;
    int key=(int)msg->wParam;
    int id=pref_command(mods,key);
    if (id && menu_bar && (GetMenuState(menu_bar,(UINT)id,MF_BYCOMMAND) & (MF_GRAYED|MF_DISABLED))) return 0;
    return id;
}
