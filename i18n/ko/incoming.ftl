# Texts of src/screens/incoming.rs: files dropped onto the window or picked in the system's window, a picture pasted.

# Over the whole window while a pack file is dragged onto it.
incoming-drop = 파일을 놓으면 안에 뭐가 들었는지 볼게요

## The system's window for picking files: what it says at its top, and the kind of files it shows
incoming-title-mods = 내 모드 고르기
incoming-kind-mods = 모드 (.jar)
incoming-title-packs = 리소스 팩 고르기
incoming-kind-packs = 리소스 팩 (.zip)
incoming-title-shaders = 셰이더 고르기
incoming-kind-shaders = 셰이더 (.zip)
incoming-title-pack = 모드팩 파일 고르기
incoming-kind-pack = 모드팩 (.mrpack, .zip)
incoming-title-picture = 모드팩 이미지 고르기
incoming-kind-picture = 이미지 (.png, .jpg, .webp, .gif)
incoming-title-world = 세계 파일 고르기
incoming-kind-world = 세계 (.mrpack, .zip)

incoming-put-packs = 리소스 팩 { $n }개를 설치할까요?
incoming-put-shaders = 셰이더 { $n }개를 설치할까요?
incoming-put-files = 파일 { $n }개를 설치할까요?
incoming-put = 설치
incoming-put-note = 게임 폴더에 복사본이 들어가고, 원래 파일은 그대로 남아요. { $kind ->
        [pack] 리소스 팩은 바로 켜져요. 끄려면 ‘{ pages-tab-packs }’ 목록에서 끄면 돼요.
        [shader] 셰이더는 바로 켜져요(여러 개면 첫 번째). 끄려면 ‘{ pages-tab-shaders }’ 목록에서 끄면 돼요.
       *[both] 바로 켜져요(셰이더는 첫 번째). 끄려면 ‘{ pages-tab-packs }’, ‘{ pages-tab-shaders }’ 목록에서 끄면 돼요.
    }
incoming-datapack = ‘{ $file }’은 데이터 팩이에요. 세계에 넣는 거라서 Modivi는 아직 못 해요.
# Dropped onto the window: files (or a folder) none of the above, so nothing happens with them.
incoming-other = 이런 파일은 Modivi가 넣지 못해요. 모드(.jar), 리소스 팩과 셰이더(.zip), 모드팩(.mrpack), 모드팩 이미지를 알아요.

# After «Вставить картинку» when the clipboard holds no picture.
incoming-no-picture = 클립보드에 이미지가 없어요. 채팅에서 모드팩 이미지를 복사하고 다시 누르세요.
