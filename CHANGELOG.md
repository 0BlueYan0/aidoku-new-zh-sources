# 來源更新紀錄

各來源新增的功能、修正的問題與版本變更。

日期是該筆紀錄寫入的日期，與合併日可能差一兩天，準確的合併時間見相關紀錄的 PR。舊來源 ID 的更新也收錄在現行來源下。

## 來源索引

目前收錄 25 個來源。點選來源名稱可查看歷次更新，各來源表格的第一列就是目前版本。

| 來源 | 來源 ID |
|---|---|
| [BOOK☆WALKER 台灣](#zhbookwalker) | `zh.bookwalker` |
| [CCC追漫台](#zhcreativecomic) | `zh.creativecomic` |
| [Webtoons 繁體中文](#zhwebtoons) | `zh.webtoons` |
| [Komiic 漫畫 (new-zh)](#zhkomiic2) | `zh.komiic2` |
| [TIBIU 漫畫在線](#zhtibiu) | `zh.tibiu` |
| [紳士漫畫 (new-zh)](#zhwnacg2) | `zh.wnacg2` |
| [喜漫漫畫](#zhfavcomic) | `zh.favcomic` |
| [嬉皮漫畫](#zhhipmh) | `zh.hipmh` |
| [輕書架](#zhlightnovel) | `zh.lightnovel` |
| [18漫畫](#zh18mh) | `zh.18mh` |
| [漫畫狗](#zhdogemanga) | `zh.dogemanga` |
| [HO5HO](#zhho5ho) | `zh.ho5ho` |
| [漫小肆韓漫](#zhmsxhm) | `zh.msxhm` |
| [vomic漫](#zhvomicmh) | `zh.vomicmh` |
| [嗶哩輕小說](#zhlinovelib) | `zh.linovelib` |
| [漫網](#zhmanwang) | `zh.manwang` |
| [MIWU迷霧漫畫](#zhmiwumh) | `zh.miwumh` |
| [漫畫1234](#zhwmh1234) | `zh.wmh1234` |
| [漫畫客](#zhyumanhua) | `zh.yumanhua` |
| [W漫畫](#zhwmanhua) | `zh.wmanhua` |
| [漫蛙漫畫](#zhmanwa) | `zh.manwa` |
| [嗶咔漫畫 (new-zh)](#zhpicacomic2) | `zh.picacomic2` |
| [NoyAcg (new-zh)](#zhnoyacg2) | `zh.noyacg2` |
| [禁漫天堂 (new-zh)](#zhjmcomic2) | `zh.jmcomic2` |
| [G站漫畫 (new-zh)](#zhgodamanga2) | `zh.godamanga2` |

## 各來源更新

各來源由新到舊排列。

<a id="zhbookwalker"></a>

### BOOK☆WALKER 台灣

`zh.bookwalker`

| 日期 | 版本 | 更新內容 | 相關紀錄 |
|---|---|---|---|
| 2026-10-20 | v2 | 改善載入失敗時的處理，詳見[共通更新](#共通更新)。 | [PR #33][pr33] |
| 2026-09-23 | v1 | 新增來源。標記已封存集數，修正同一本書重新開啟時的續期與 991 錯誤。 | [PR #9][pr9] |

<a id="zhcreativecomic"></a>

### CCC追漫台

`zh.creativecomic`

| 日期 | 版本 | 更新內容 | 相關紀錄 |
|---|---|---|---|
| 2026-11-10 | v3 | 這個帳號還沒購買或租借的付費章節會鎖住，購買後重新整理就解鎖。`Season N` 與第N季填成卷號，`Ep N` 填成話數。上線預告這類只寫作品名的章節不再被當成話數。分成多個篇章、每篇從第一話重算的作品，篇章填成卷號，章節標題加上篇章名，特刊兩個都不填。沒有話數的章節（特別篇、公告）標題前面加上站方的標籤。詳見[共通更新](#共通更新)。 | [issue #58][issue58]、[PR #59][pr59] |
| 2026-10-20 | v2 | 改善載入失敗時的處理，詳見[共通更新](#共通更新)。 | [PR #33][pr33] |
| 2026-09-22 | v1 | 新增來源。支援網頁登入、帳號資訊、金幣／點數顯示與自動續期。免費章節不再誤標付費，章節標題說明購買途徑。修正下拉刷新卡住、設定頁按鈕失效、清除登入與離線誤判。 | [PR #8][pr8] |

<a id="zhwebtoons"></a>

### Webtoons 繁體中文

`zh.webtoons`

舊 ID 為 `zh-hant.webtoons`。

| 日期 | 版本 | 更新內容 | 相關紀錄 |
|---|---|---|---|
| 2026-11-10 | v20 | 需要官方 App 才能看的章節會鎖住，帳號已擁有的不鎖。條漫以外的作品依標題填入話數，第N季填成卷號。詳見[共通更新](#共通更新)。 | [issue #58][issue58]、[PR #59][pr59] |
| 2026-10-20 | v19 | 改善載入失敗時的處理。篩選器補標題，移除沒有對應列表的「全部」，修正部分搜尋文字無法正確查詢。 | [PR #33][pr33] |
| 2026-10-17 | v18 | 補上 App 章節清單與免費閱讀、官方網頁登入及已購章節閱讀。修正登入狀態、章節標題與圖片相容性，保留公開網頁閱讀的備援路徑。 | [PR #32][pr32] |
| 2026-10-16 | v17 | 首頁各列同時載入，加快內容與封面出現。 | [PR #30][pr30] |
| 2026-09-15 | v16 | 修正來源圖示與套件相容性。 | [8ca5c70][8ca5c70] |
| 2026-03-19 | v15 | 來源 ID 從 `zh-hant.webtoons` 改為 `zh.webtoons`。 | [2fa3901][2fa3901] |
| 2026-03-18 | v14 | 首頁先顯示各列再逐列載入。不再讀到快取的舊資料。 | [547361e][547361e] |
| 2026-03-12 | v12 | 改善章節無法載入時的錯誤處理。 | [PR #1][pr1] |
| 2026-02-26 | v11 | 新增繁體中文來源。 | [59dde24][59dde24] |

<a id="zhkomiic2"></a>

### Komiic 漫畫 (new-zh)

`zh.komiic2`

舊 ID 為 `zh.komiic`。

| 日期 | 版本 | 更新內容 | 相關紀錄 |
|---|---|---|---|
| 2026-11-10 | v3 | 單行本填入卷號。詳見[共通更新](#共通更新)。 | [issue #58][issue58]、[PR #59][pr59] |
| 2026-10-20 | v2 | 改善載入失敗時的處理。修正分類篩選，並補上篩選器標題。顯示名稱加上 `(new-zh)`。 | [PR #33][pr33] |
| 2026-10-17 | v1（新 ID） | 改為 `zh.komiic2`，避免與官方來源互相覆蓋，版號重新開始。舊來源須移除後重新安裝，書庫、進度與登入不自動搬移。 | [PR #31][pr31] |
| 2026-10-16 | 舊 ID v13 | 首頁各列同時載入。 | [PR #30][pr30] |
| 2026-09-22 | 舊 ID v12 | 修正設定頁無法操作，統一帳號群組位置與說明文字。 | [PR #8][pr8] |
| 2026-09-17 | 舊 ID v11 | 保留登入狀態，登入過期時自動重新登入。登入被拒後停止反覆嘗試，減少無法登入時的等待。 | [PR #4][pr4] |
| 2026-09-15 | 舊 ID v10 | 修正來源圖示與套件相容性。 | [8ca5c70][8ca5c70] |
| 2026-03-18 | 舊 ID v9 | 顯示名稱改回「Komiic 漫畫」。首頁先顯示各列再逐列載入。不再讀到快取的舊資料。 | [547361e][547361e] |
| 2026-03-14 | 舊 ID v7 | 新增 Komiic 來源。 | [PR #2][pr2] |

<a id="zhtibiu"></a>

### TIBIU 漫畫在線

`zh.tibiu`

| 日期 | 版本 | 更新內容 | 相關紀錄 |
|---|---|---|---|
| 2026-11-10 | v7 | 第N季填成卷號，外傳、範圍與卷的附錄不再填入號碼。詳見[共通更新](#共通更新)。 | [issue #58][issue58]、[PR #59][pr59] |
| 2026-10-20 | v6 | 改善載入失敗時的處理，詳見[共通更新](#共通更新)。 | [PR #33][pr33] |
| 2026-09-18 | v5 | 新增來源，以訪客身分使用。修正部分簡介造成列表消失，章節依章節號排序，預設條漫閱讀方向，介面文字改繁體。 | [PR #5][pr5] |

<a id="zhwnacg2"></a>

### 紳士漫畫 (new-zh)

`zh.wnacg2`

舊 ID 為 `zh.wnacg`。

| 日期 | 版本 | 更新內容 | 相關紀錄 |
|---|---|---|---|
| 2026-12-01 | v6 | 新增「顯示 AI 上色」設定（預設關），登入後網站已上色完成的作品會顯示彩色版，可與 AI 翻譯同時開啟。 | [PR #66][pr66] |
| 2026-11-03 | v5 | 新增「AI 翻譯」設定（預設關閉，須登入）：日語的同人誌、單行本、雜誌可在閱讀時顯示網站已翻好的繁體或簡體譯文。 | [PR #46][pr46] |
| 2026-11-01 | v4 | 新增兩個鏡像網域。列表不再重複列出合集內的單話。 | [PR #42][pr42] |
| 2026-10-30 | v3 | 支援網頁登入後閱讀韓漫，韓漫合集依章節呈現。 | [PR #39][pr39] |
| 2026-10-20 | v2 | 改善載入失敗時的處理。顯示名稱加上 `(new-zh)`。 | [PR #33][pr33] |
| 2026-10-17 | v1（新 ID） | 改為 `zh.wnacg2`，避免與官方來源互相覆蓋，版號重新開始。舊來源須移除後重新安裝，書庫、進度與登入不自動搬移。 | [PR #31][pr31] |
| 2026-10-16 | 舊 ID v6 | 首頁各列同時載入。 | [PR #30][pr30] |
| 2026-09-18 | 舊 ID v5 | 新增來源。修正部分作品閱讀方向錯誤。 | [PR #6][pr6] |

<a id="zhfavcomic"></a>

### 喜漫漫畫

`zh.favcomic`

| 日期 | 版本 | 更新內容 | 相關紀錄 |
|---|---|---|---|
| 2026-11-10 | v6 | 未登入時會員與金幣章節會鎖住，帳號密碼失效時也照未登入處理，重新登入後解鎖。第N卷、第N季填成卷號，中文數字的話數也會辨識。詳見[共通更新](#共通更新)。 | [issue #58][issue58]、[PR #59][pr59] |
| 2026-10-20 | v5 | 改善載入失敗時的處理，詳見[共通更新](#共通更新)。 | [PR #33][pr33] |
| 2026-10-16 | v4 | 首頁各列同時載入。 | [PR #30][pr30] |
| 2026-10-09 | v3 | 改善作品分級判斷與登入狀態自動更新，減少反覆登入。 | [PR #20][pr20] |
| 2026-09-22 | v2 | 修正設定頁失效，統一帳號群組與文案。改善裝置數上限及登入失敗提示，裝置額滿時停止重試。修正登出後設定刷新、帳號資訊更新與登出逾時。 | [PR #8][pr8] |
| 2026-09-18 | v1 | 新增來源。 | [PR #7][pr7] |

<a id="zhhipmh"></a>

### 嬉皮漫畫

`zh.hipmh`

| 日期 | 版本 | 更新內容 | 相關紀錄 |
|---|---|---|---|
| 2026-11-10 | v4 | 第N季改填成卷號，不再當成話數。第N卷與中文數字的話數也會辨識。詳見[共通更新](#共通更新)。 | [issue #58][issue58]、[PR #59][pr59] |
| 2026-11-02 | v3 | 修正最新章節未更新。 | [PR #44][pr44] |
| 2026-10-20 | v2 | 改善載入失敗時的處理，詳見[共通更新](#共通更新)。 | [PR #33][pr33] |
| 2026-09-24 | v1 | 新增來源。 | [PR #10][pr10] |

<a id="zhlightnovel"></a>

### 輕書架

`zh.lightnovel`

| 日期 | 版本 | 更新內容 | 相關紀錄 |
|---|---|---|---|
| 2026-11-10 | v3 | 未登入時全部章節鎖住。閱讀等級不足的書，在詳情頁重新整理後章節會鎖住。詳見[共通更新](#共通更新)。 | [issue #58][issue58]、[PR #59][pr59] |
| 2026-10-20 | v2 | 改善載入失敗時的處理，詳見[共通更新](#共通更新)。 | [PR #33][pr33] |
| 2026-10-01 | v1 | 新增來源，支援自動簽到。 | [PR #11][pr11] |

<a id="zh18mh"></a>

### 18漫畫

`zh.18mh`

| 日期 | 版本 | 更新內容 | 相關紀錄 |
|---|---|---|---|
| 2026-11-10 | v5 | 章節填入話數與卷號，第N卷、第N季填成卷號，中文數字的話數也會辨識。詳見[共通更新](#共通更新)。 | [issue #58][issue58]、[PR #59][pr59] |
| 2026-10-20 | v4 | 改善載入失敗時的處理，詳見[共通更新](#共通更新)。 | [PR #33][pr33] |
| 2026-10-15 | v3 | 支援自架 Cloudflare 轉發伺服器。 | [PR #28][pr28] |
| 2026-10-02 | v2 | 新增來源。 | [PR #12][pr12] |

<a id="zhdogemanga"></a>

### 漫畫狗

`zh.dogemanga`

| 日期 | 版本 | 更新內容 | 相關紀錄 |
|---|---|---|---|
| 2026-11-10 | v3 | 沒有「第」的話數（`311話`）與單行本分頁的卷號可以辨識，第N季填成卷號。只有一話又沒有號碼的作品填成第 1 話。站方同時列在番外篇的章節（例如 `第16.2話`），跟其他章節不撞號就填入話數。詳見[共通更新](#共通更新)。 | [issue #58][issue58]、[PR #59][pr59] |
| 2026-10-20 | v2 | 改善載入失敗時的處理，詳見[共通更新](#共通更新)。 | [PR #33][pr33] |
| 2026-10-03 | v1 | 新增來源。 | [PR #13][pr13] |

<a id="zhho5ho"></a>

### HO5HO

`zh.ho5ho`

| 日期 | 版本 | 更新內容 | 相關紀錄 |
|---|---|---|---|
| 2026-11-10 | v5 | 第N卷、第N季填成卷號。詳見[共通更新](#共通更新)。 | [issue #58][issue58]、[PR #59][pr59] |
| 2026-10-20 | v4 | 改善載入失敗時的處理，詳見[共通更新](#共通更新)。 | [PR #33][pr33] |
| 2026-10-16 | v3 | 首頁各列同時載入。 | [PR #30][pr30] |
| 2026-10-03 | v2 | 新增來源。 | [PR #14][pr14] |

<a id="zhmsxhm"></a>

### 漫小肆韓漫

`zh.msxhm`

| 日期 | 版本 | 更新內容 | 相關紀錄 |
|---|---|---|---|
| 2026-11-10 | v10 | 中文數字的話數可以辨識，第N卷、第N季填成卷號。詳見[共通更新](#共通更新)。 | [issue #58][issue58]、[PR #59][pr59] |
| 2026-10-20 | v9 | 改善載入失敗時的處理，詳見[共通更新](#共通更新)。 | [PR #33][pr33] |
| 2026-10-16 | v8 | 書庫封面跟著設定頁所選網域載入。首頁各列同時載入。 | [PR #30][pr30] |
| 2026-10-03 | v7 | 新增來源。 | [PR #15][pr15] |

<a id="zhvomicmh"></a>

### vomic漫

`zh.vomicmh`

| 日期 | 版本 | 更新內容 | 相關紀錄 |
|---|---|---|---|
| 2026-11-10 | v5 | 未登入時全部章節鎖住。章節填入話數與卷號，整部都沒有話數的作品依章節順序編號。詳見[共通更新](#共通更新)。 | [issue #58][issue58]、[PR #59][pr59] |
| 2026-10-20 | v4 | 改善載入失敗時的處理，詳見[共通更新](#共通更新)。 | [PR #33][pr33] |
| 2026-10-16 | v3 | 首頁各列同時載入。 | [PR #30][pr30] |
| 2026-10-03 | v2 | 新增來源。 | [PR #16][pr16] |

<a id="zhlinovelib"></a>

### 嗶哩輕小說

`zh.linovelib`

| 日期 | 版本 | 更新內容 | 相關紀錄 |
|---|---|---|---|
| 2026-11-10 | v4 | 站方未開放的章節會鎖住，章節填入卷號。修正封面載入不出來。詳見[共通更新](#共通更新)。 | [issue #58][issue58]、[PR #59][pr59] |
| 2026-10-20 | v3 | 改善載入失敗時的處理。標示站方未開放的章節，開啟時顯示錯誤提示，修正多題材篩選。將推薦／鮮花的期間排序改成更明確的名稱。 | [PR #33][pr33] |
| 2026-10-16 | v2 | 書庫封面跟著設定頁所選網域載入。 | [PR #30][pr30] |
| 2026-10-04 | v1 | 新增來源。 | [PR #17][pr17] |

<a id="zhmanwang"></a>

### 漫網

`zh.manwang`

| 日期 | 版本 | 更新內容 | 相關紀錄 |
|---|---|---|---|
| 2026-11-10 | v4 | 第N卷、第N季填成卷號，中文數字的話數也會辨識。詳見[共通更新](#共通更新)。 | [issue #58][issue58]、[PR #59][pr59] |
| 2026-10-20 | v3 | 改善載入失敗時的處理，詳見[共通更新](#共通更新)。 | [PR #33][pr33] |
| 2026-10-16 | v2 | 首頁各列同時載入。 | [PR #30][pr30] |
| 2026-10-09 | v1 | 新增來源。 | [PR #19][pr19] |

<a id="zhmiwumh"></a>

### MIWU迷霧漫畫

`zh.miwumh`

巴卡漫畫（`zh.bakamh2`）換網域與名稱後重新上架，舊來源須移除後重新安裝，書庫與閱讀進度不會搬過來。

| 日期 | 版本 | 更新內容 | 相關紀錄 |
|---|---|---|---|
| 2026-12-19 | v3 | 網址選單可切換 miwumh.com、miwumiwu.cv、miwumh1.cv，設定頁每個網址各有一個「通過驗證」按鈕。存過帳號密碼時，換網址後會自動登入。修正沒有設定轉發伺服器時登入失敗。站方新增的「動畫」分類是影片，App 無法播放，列表與搜尋不再顯示這類作品，篩選器也拿掉「動畫」。首頁整個被擋住時改成顯示錯誤，不再只是空白。 | [PR #69][pr69] |
| 2026-12-02 | v2 | 沒有設定轉發伺服器時，首頁、搜尋、詳情、登入與閱讀不再被 Cloudflare 驗證擋住、載入不出內容。設定頁的「通過驗證」改成章節打不開時才需要按，「清除驗證」改名為「重設驗證」。需要 App 0.9.0 以上。 | [PR #67][pr67] |
| 2026-11-28 | v1 | 新增來源，網址為 miwumh.com。整站要登入才看得到作品，未登入時會顯示錯誤。狀態篩選多了休刊與即將推出，列表名稱照新站。閱讀時圖片主機也有 Cloudflare 驗證，第一次開一話會跳出驗證視窗，通過後一段時間內不再跳，設了轉發伺服器則不會跳。 | [PR #65][pr65] |

<a id="zhbakamh2"></a>

### ~~巴卡漫畫 (new-zh)~~（已關站）

`zh.bakamh2`

舊 ID 為 `zh.bakamh`。

| 日期 | 版本 | 更新內容 | 相關紀錄 |
|---|---|---|---|
| 2026-11-25 | 未升版 | 站方已關站，從來源清單移除。已安裝的來源不會自動移除，請自行移除。 | [PR #64][pr64] |
| 2026-11-10 | v7 | 未登入時「需登入」的章節會鎖住，搶先看的章節一律鎖住。章節填入卷號，第N季填成卷號。詳見[共通更新](#共通更新)。 | [issue #58][issue58]、[PR #59][pr59] |
| 2026-11-06 | v6 | 修正閱讀頁解不出圖片。 | [PR #55][pr55] |
| 2026-10-30 | v5 | 修正下載或連續閱讀後章節變成表情圖。 | [PR #41][pr41] |
| 2026-10-29 | v4 | 修正閱讀頁圖片被換成站方阻擋圖。 | [PR #37][pr37] |
| 2026-10-28 | v3 | 修正站方改版後首頁與搜尋無法顯示作品。 | [PR #36][pr36] |
| 2026-10-20 | v2 | 改善載入失敗時的處理。顯示名稱加上 `(new-zh)`。 | [PR #33][pr33] |
| 2026-10-17 | v1（新 ID） | 改為 `zh.bakamh2`，避免與官方來源互相覆蓋，版號重新開始。舊來源須移除後重新安裝，書庫、進度與登入不自動搬移。 | [PR #31][pr31] |
| 2026-10-16 | 舊 ID v6 | 書庫封面跟著所選網域載入。改善首頁載入速度及空白搜尋造成來源卡住的問題。 | [PR #30][pr30] |
| 2026-10-15 | 舊 ID v5 | 支援自架 Cloudflare 轉發伺服器。 | [PR #28][pr28] |
| 2026-10-13 | 舊 ID v4 | 改善閱讀、搜尋與列表遇到 Cloudflare 驗證時的處理。 | [PR #26][pr26] |
| 2026-10-10 | 舊 ID v3 | 新增來源。 | [PR #23][pr23] |

<a id="zhwmh1234"></a>

### 漫畫1234

`zh.wmh1234`

| 日期 | 版本 | 更新內容 | 相關紀錄 |
|---|---|---|---|
| 2026-11-10 | v5 | 沒有「第」的話數（`147话`）、中文數字的話數可以辨識，第N季填成卷號。詳見[共通更新](#共通更新)。 | [issue #58][issue58]、[PR #59][pr59] |
| 2026-10-24 | v4 | 修正站方改版後讀不到章節，並自動遷移以保留既有閱讀記錄。 | [PR #35][pr35] |
| 2026-10-20 | v3 | 改善載入失敗時的處理，詳見[共通更新](#共通更新)。 | [PR #33][pr33] |
| 2026-10-16 | v2 | 首頁各列同時載入。 | [PR #30][pr30] |
| 2026-10-10 | v1 | 新增來源。 | [PR #24][pr24] |

<a id="zhyumanhua"></a>

### 漫畫客

`zh.yumanhua`

| 日期 | 版本 | 更新內容 | 相關紀錄 |
|---|---|---|---|
| 2026-11-10 | v4 | 多數作品的話數（`112_標題`）原本讀不到，現在可以辨識。第N季填成卷號。詳見[共通更新](#共通更新)。 | [issue #58][issue58]、[PR #59][pr59] |
| 2026-10-20 | v3 | 改善載入失敗時的處理，詳見[共通更新](#共通更新)。 | [PR #33][pr33] |
| 2026-10-16 | v2 | 修正 App 自動搜尋時來源長時間卡住的問題。 | [PR #30][pr30] |
| 2026-10-13 | v1 | 新增來源。 | [PR #27][pr27] |

<a id="zhwmanhua"></a>

### W漫畫

`zh.wmanhua`

| 日期 | 版本 | 更新內容 | 相關紀錄 |
|---|---|---|---|
| 2026-11-10 | v2 | 單行本填入卷號，第N季填成卷號，番外不填號碼。詳見[共通更新](#共通更新)。 | [issue #58][issue58]、[PR #59][pr59] |
| 2026-11-03 | v1 | 新增來源。 | [PR #52][pr52] |

<a id="zhmanwa"></a>

### 漫蛙漫畫

`zh.manwa`

| 日期 | 版本 | 更新內容 | 相關紀錄 |
|---|---|---|---|
| 2026-11-10 | v2 | 第N卷原本被填成話數，改成卷號。第N季填成卷號，中文數字的話數也會辨識。詳見[共通更新](#共通更新)。 | [issue #58][issue58]、[PR #59][pr59] |
| 2026-11-05 | v1 | 新增來源。 | [PR #54][pr54] |

<a id="zhpicacomic2"></a>

### 嗶咔漫畫 (new-zh)

`zh.picacomic2`

| 日期 | 版本 | 更新內容 | 相關紀錄 |
|---|---|---|---|
| 2026-11-17 | v3 | 線路連不上或伺服器出錯時，下一次讀取自動改用其他線路，約 10 分鐘後重新測試全部線路。PicaWeb 換網域後，還連得上的舊網域與內建網域會留在線路選單當備援。 | [PR #61][pr61] |
| 2026-11-16 | v2 | 代理線路改成從 PicaWeb 取得，站方換網域不用等來源更新。打開設定頁時列出目前的線路並標出連不上的，每天也會自動更新一次。選的線路連不上時改用其他能連的線路。新增「自訂網址」可以自己填代理網域。「線路」與「分流」移到設定頁最下方。需要 Aidoku 0.8.3 以上。 | [issue #56][issue56]、[PR #60][pr60] |
| 2026-11-08 | v1 | 新增來源。可切換代理線路，帳密登入並在設定頁顯示帳號資訊，可開啟每日自動打卡，可依標籤與分類屏蔽作品。與官方嗶咔來源 `zh.picacomic` 不同 ID，可以同時安裝。 | [PR #57][pr57] |

<a id="zhnoyacg2"></a>

### NoyAcg (new-zh)

`zh.noyacg2`

| 日期 | 版本 | 更新內容 | 相關紀錄 |
|---|---|---|---|
| 2026-11-22 | v1 | 新增來源。可以設定封鎖關鍵字，標題、作者或標籤含有關鍵字的作品不會顯示，也能填 NID 封鎖單一作品。設定頁顯示帳號資訊（積分、今日簽到），切換分流伺服器後自動重新登入。與官方 NoyAcg 來源 `zh.noyacg` 不同 ID，可以同時安裝。 | [issue #62][issue62]、[PR #63][pr63] |

<a id="zhjmcomic2"></a>

### 禁漫天堂 (new-zh)

`zh.jmcomic2`

| 日期 | 版本 | 更新內容 | 相關紀錄 |
|---|---|---|---|
| 2026-12-22 | v1 | 新增來源。設定頁可以切換線路1 到線路5，也能自己填 API 網域，選的線路連不上時自動改用下一條。與官方禁漫天堂來源 `zh.jmcomic` 不同 ID，可以同時安裝。 | [issue #68][issue68]、[PR #70][pr70] |

<a id="zhgodamanga2"></a>

### G站漫畫 (new-zh)

`zh.godamanga2`

| 日期 | 版本 | 更新內容 | 相關紀錄 |
|---|---|---|---|
| 2026-12-23 | v1 | 新增來源。可以切換八個網址，也能自訂網址，圖片可以選主線路或備用線路。與官方 G站漫畫來源 `zh.godamanga` 不同 ID，可以同時安裝。 | [issue #71][issue71]、[PR #72][pr72] |

## 共通更新

### 2026-11-10：讀不了的章節會鎖住，章節填入卷號

- 這個帳號目前確定讀不了的章節會顯示鎖頭，不能點開。登入、購買或升級後，在詳情頁重新整理就解鎖，解鎖的章節會列進「更新」。原本標題上的價格與「需登入」提示照留。
- 章節號與卷號照標題填寫，追蹤器可以同步閱讀進度。第N卷、第N季填成卷號，番外、特別篇、範圍（`第1-3話`）與卷的附錄（`第3卷 後記`）不填號碼。
- 卷號前面沒有「第」的標題（`3卷 第5話`、`2季 第5話`）與有「第」的同樣辨識。
- 整部作品的章節都沒有話數時，依章節順序編號，最舊的是第 1 話。
- 章節標題照站方原文。
- 各來源依實際情況調整，版本及個別修正見上方來源紀錄。

相關紀錄：[issue #58][issue58]、[PR #59][pr59]。

### 2026-10-20：改善載入失敗與內容不完整時的處理

- 改善各來源的錯誤提示，遇到缺頁、缺圖或空白內容時回報失敗，避免把不完整內容當成完整結果。
- 改善載入失敗時的處理，避免既有作品詳情與章節清單被錯誤結果覆蓋。
- 各來源依實際情況調整，版本及個別修正見上方來源紀錄。

相關紀錄：[PR #33][pr33]。

## 已移除來源

### koobone（multi.koobone）

| 日期 | 版本 | 更新內容 | 相關紀錄 |
|---|---|---|---|
| 2026-02-26 | 已移除 | 移除未完成的來源。 | [1c4c6e9][1c4c6e9] |
| 2026-02-26 | v1（未完成） | 加入 koobone 來源，尚未完成。 | [25f2907][25f2907] |

[1c4c6e9]: https://github.com/0BlueYan0/aidoku-new-zh-sources/commit/1c4c6e95e67770e36ca20cba0b6bd888e77c6a7f
[25f2907]: https://github.com/0BlueYan0/aidoku-new-zh-sources/commit/25f2907642d7925c10e22d82dfef5a4487b4d763
[2fa3901]: https://github.com/0BlueYan0/aidoku-new-zh-sources/commit/2fa3901b6170b05f58e6e8d555ed62f8f145b71d
[547361e]: https://github.com/0BlueYan0/aidoku-new-zh-sources/commit/547361e3eaedf27a10b30eaea054bddf992ca616
[59dde24]: https://github.com/0BlueYan0/aidoku-new-zh-sources/commit/59dde2463f36f2d4aa1f6c102ac21aa4be4b1d64
[8ca5c70]: https://github.com/0BlueYan0/aidoku-new-zh-sources/commit/8ca5c70cb8267af66ec7e7d242371773a2b1744c
[pr1]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/1
[pr10]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/10
[pr11]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/11
[pr12]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/12
[pr13]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/13
[pr14]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/14
[pr15]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/15
[pr16]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/16
[pr17]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/17
[pr19]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/19
[pr2]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/2
[pr20]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/20
[pr23]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/23
[pr24]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/24
[pr26]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/26
[pr27]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/27
[pr28]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/28
[pr30]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/30
[pr31]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/31
[pr32]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/32
[pr33]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/33
[pr35]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/35
[pr36]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/36
[pr37]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/37
[pr39]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/39
[pr4]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/4
[pr41]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/41
[pr42]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/42
[pr44]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/44
[pr46]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/46
[pr5]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/5
[pr52]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/52
[pr54]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/54
[pr55]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/55
[pr57]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/57
[pr59]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/59
[pr60]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/60
[pr61]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/61
[pr6]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/6
[pr7]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/7
[pr8]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/8
[pr9]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/9
[issue56]: https://github.com/0BlueYan0/aidoku-new-zh-sources/issues/56
[issue58]: https://github.com/0BlueYan0/aidoku-new-zh-sources/issues/58
[issue62]: https://github.com/0BlueYan0/aidoku-new-zh-sources/issues/62
[pr63]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/63
[pr64]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/64
[pr65]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/65
[pr66]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/66
[pr67]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/67
[pr69]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/69
[pr70]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/70
[pr72]: https://github.com/0BlueYan0/aidoku-new-zh-sources/pull/72
[issue68]: https://github.com/0BlueYan0/aidoku-new-zh-sources/issues/68
[issue71]: https://github.com/0BlueYan0/aidoku-new-zh-sources/issues/71
