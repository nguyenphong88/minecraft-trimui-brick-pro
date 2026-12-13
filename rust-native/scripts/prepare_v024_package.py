from pathlib import Path
import json,shutil
R=Path('E:/casino-99/minecraft-trimui-brick-pro/rust-native')
# Build script is frozen. All package checks require the final ELF and all14successful groups.
p=R/'scripts/package_v024.py';s=(R/'scripts/package_v023.py').read_text().replace('v023','v024').replace('0.23','0.24').replace("'save_version':18","'save_version':19");s=s.replace("paths={'tools':","paths={'async-save':R/'reports/v024-async-save-arm64.json','foliage':R/'reports/v024-foliage-arm64.json','save-mainloop':R/'private/bedrock-v024/save-mainloop-arm64/result.json','environment':R/'private/bedrock-v024/environment-arm64/result.json','tools':");s=s.replace("for group in ['tools'","for group in ['environment','save-mainloop','tools'");s=s.replace('expanded tools, crafting, farming, cooking and survival.','background autosave, underwater fog, leaf decay, interaction and tools.');s=s.replace("['v024-tools-reference.json','v024-tools-contract.json','v024-checklist-validation.json']","['v024-tools-reference.json','v024-tools-contract.json','v024-checklist-validation.json','v024-fog-reference.json']");p.write_text(s)
p=R/'scripts/finalize_v024.py';s=(R/'scripts/finalize_v023.py').read_text().replace('v023','v024').replace('V023','V024').replace('0.23','0.24').replace('len(gates)==10','len(gates)==14').replace('==104','==115').replace("'runtime_gates':10","'runtime_gates':14").replace("'same_ELF_runtime_gates':10","'same_ELF_runtime_gates':14").replace("'captured_final_frames':104","'captured_final_frames':115").replace("'captured_frames':104","'captured_frames':115").replace("'save_version':18","'save_version':19").replace('range(12,23)','range(12,24)').replace('10sameELFgateGroups PASS,104finalframes','14sameELFgateGroups PASS,115finalframes').replace('save18backup','save19backup');p.write_text(s)
p=R/'scripts/zip_owner_v024.py';p.write_text((R/'scripts/zip_owner_v023.py').read_text().replace('v023','v024').replace('0.23','0.24'))
p=R/'scripts/import_v024_owner_assets.py';p.write_text((R/'scripts/import_v023_owner_assets.py').read_text().replace('v023','v024'))
p=R/'scripts/prepare_v024_visual_review.py';s=(R/'scripts/prepare_v023_visual_review.py').read_text().replace('v023','v024');a=s.index('groups=');b=s.index(';files={}',a);s=s[:a]+"groups={'environment':['waterabove','waterbelow','waterup','watergap','leafbefore','leafdecay','grass','reachnear','reachfar'],'save-mainloop':['plain','craft'],'tools':['tool110-first','tool112-first','tool110-front'],'mainloop':['sleep','wake'],'production':['catalog','craftarrows']}"+s[b:];p.write_text(s)
# This importer still uses exactly the21texture pins already validated; no added commercial pixels.
d=R/'release-v024-docs';d.mkdir(exist_ok=True)
(d/'DOC-TRUOC-KHI-COPY.txt').write_text('''BRICKRUST 0.24 ALPHA — TRIMUI BRICK PRO TG4040 STOCK OS

Gói này dành để test trên máy thật. Engine Rust ARM64 gốc của dự án; chưa đạt 1:1 Minecraft Bedrock.
Trước khi cập nhật, sao lưu nguyên thư mục Apps/BrickRust, đặc biệt data/ và skin riêng.

Cách cập nhật:
- Chép đè bin/, launch.sh, config.json, icon.png và build-info.json.
- Chép đè data/bedrock.brpack và data/expansion.brtex từ gói đầy đủ.
- Giữ world*.bin, settings.cfg, input.cfg, skin.txt và skin tự thêm. Chỉ thêm skin mặc định còn thiếu, không đè skin đã chỉnh.
- Mở Apps > BrickRust: /mnt/SDCARD/Apps/BrickRust/launch.sh.

SAVE 19: có trạng thái lá người chơi đặt. Lần lưu đầu sẽ tạo backup theo phiên bản cũ trước khi đổi world.
0.23 không đọc được save19. Nếu quay lại0.23, khôi phục đúng file world.v18-backup.bin / world-2.v18-backup.bin… tương ứng; tuyệt đối không đổi nhãn version của file19.

Giới hạn lá cũ:0.23 không lưu cờ lá đặt. Lá có sẵn id6 được coi là tự nhiên, nên có thể mục nếu không nối với gỗ. Chỉ lá đặt từ0.24 có trạng thái giữ lại chắc chắn. Nên test cơ chế cây ở world mới hoặc bản sao lưu.

Nguồn tạo khựng autosave đã được sửa bằng1snapshot/1writer nền. Lưu thủ công, chuyển world và thoát vẫn chờ ghi xong để bảo vệ dữ liệu.
Gói đầy đủ OWNER-ONLY có tài nguyên trích xuất tại chỗ từ bản game hợp pháp của bạn: chỉ dùng cá nhân, không phân phối lại.
Gói engine/source công khai không chứa texture/model thương mại, tài khoản, token, world người dùng hay guest OS.

Thiết bị0.24/PowerVR/ALSA thật: NOT TESTED. ARM64 fixture không phải xác nhận máy thật hết giật.
Checklist trên PC: Checklist/BEDROCK-CHECKLIST.html.
''',encoding='utf-8')
(d/'TEST-MOT-LUOT.txt').write_text('''TEST GỘP 0.24
1. Backup trước; mở world0.23, di chuyển/chế tạo ít nhất3phút để qua nhiều chu kỳ autosave45giây.
   Thử cả đứng yên, mở crafting, đào/đặt liên tục; ghi nhận nếu còn khựng và thao tác đang làm.
2. Trong lúc chơi, chỉnh block/túi đồ rồi thoát bằng menu. Mở lại: block, số lượng, độ bền, rương và furnace phải còn đúng.
3. Chặt hết thân cây tự nhiên: gỗ còn lại không tự đổ; lá rời gỗ mục dần, có hạt lá. Lá mới đặt thủ công phải giữ lại, kể cả sau lưu–mở lại.
   Ở world cũ, cờ lá đặt chưa từng được lưu; xem cảnh báo trong DOC-TRUOC-KHI-COPY.
4. Lặn, nhìn ngang, ngước lên mặt nước rồi nổi lên. Thử đi qua ranh giới các ô nước khi đang lặn: fog không được tắt/bật như có khe khí.
5. Phá cỏ không ra hạt: thông báo NO ITEM DROP, không được hiện CLEARED AIR. Nếu ra hạt: WHEAT SEEDS.
6. Tầm đào controller5block: thử mục tiêu gần và ngoài tầm, cả Creative/Survival. Đánh mob vẫn dùng tầm riêng.
7. Khối sáng trước tênLAMP nay làGLOWSTONE. Đây không phải lava và chưa có logic lava.
8. Thử lại21công cụ/công thức từ0.23, giường/cửa đôi/chest54/furnace/villager, góc nhìn1/3, skin và âm thanh.
9. Chơi20+phút ở nơi nhiều lá/nước; kiểm FPS và thoát an toàn về menuStock.

Khi gửi log, giữ cả logs/runtime.log và runtime.previous.log. Log mới có SAVE_PROFILE, FRAME_STALL, PERFORMANCE_CONTEXT, AUTOSAVE_QUEUED/COMPLETE.
FPS bình thường bị giới hạn30; thông số FPS trên fixture PC không đại diện PowerVR thật.
Nếu lỗi ghi được báo, giữ nguyên world và backup, không tự sửa header/format save.
''',encoding='utf-8')
(d/'NGUON-VA-GIOI-HAN.txt').write_text('''NGUỒN / GIỚI HẠN
- Dữ liệu tham chiếu: bộ cài Bedrock1.26.6501.0 trên D:, chỉ đọc. Không đọc tài khoản/token/world của Minecraft gốc.
- Fog: plains_fog_setting.json từ layer vanilla_1.19.0 đã pinSHA; màu#44AFF5, khoảng60m và mốc chuyển5/30giây. Stack đang hoạt động chưa được kiểm bằng runtime gốc; chưa có fog theo mọi biome/hiệu ứng.
- Lá: liên kết với gỗ qua tối đa4block theo Bedrock. Scheduler native giới hạn2leaf/tick, queue4096 và8cột reconcile/tick. Thời điểm/RNG/loot chưa phải bộ máy Bedrock đầy đủ; hiện có hạt lá và sapling subset.
- Lá mới đặt dùng blockstate62 nội bộ, item trả về vẫn làLEAVES id6. Save19 có backup, không sửa voxel khi chỉ migration18→19.
- Tầm tương tác block tay cầm5m; tầm mob tách riêng. 0.24 không thêm engine lava.
- https://minecraft.wiki/w/Leaves
- https://minecraft.wiki/w/Player
- https://minecraft.wiki/w/Fog_definition
- Metadata Mojang bổ sung vẫn pincommit15701fa9c13923f12662984c32c124327e40e3d3; chưa xác minh khớp tuyệt đối package đã cài.
- Provenance toolchain trong Source/Provenance; nguyên bản commercial pixels/models chỉ có trong gói owner cá nhân.
- Bộ kiểm ARM64: CortexA53,Stockglibc2.33,kernel6.1+syscallfilter cho giới hạn4.9; GLES dùngMesa softpipe. Máy thật0.24 NOT TESTED.
''',encoding='utf-8')
p=R/'SAVE-FORMAT.txt';s=p.read_text(encoding='utf-8');s+='\n0.24 SAVE19: layout18 unchanged; voxel62 distinguishes persistent player-placed leaves from natural/legacy6. ItemIDs unchanged; mining62 returns6. Loader1..18 retained, versioned byte-exact backup before firstnewsave; legacy6placedflag was neverrecorded. Leafqueue transient/reconciled incrementally; snapshots bounded1writer, explicitflush beforeworldswitch/quit.\n';p.write_text(s,encoding='utf-8')
print('PACKAGE14GATES_115FRAMES_AND_OWNER_DOCS_PREPARED')
