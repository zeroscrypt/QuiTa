# Changelog

## [1.10.1](https://github.com/zeroscrypt/QuiTa/compare/v1.10.0...v1.10.1) (2027-01-02)


### Исправлено

* **backup:** заменять копию только после успешной проверки SQLite ([0f7f7d3](https://github.com/zeroscrypt/QuiTa/commit/0f7f7d345fb10b5b6f1dce2d4b1e2d83c3e9ba37))
* **db:** атомарно применять миграции и восстанавливать пропущенные версии ([4bc3c9a](https://github.com/zeroscrypt/QuiTa/commit/4bc3c9abb9cacd38760afc640c863eafaa995b2c))
* **deps:** заменить chrono на time с сохранением форматов дат ([74cad66](https://github.com/zeroscrypt/QuiTa/commit/74cad66f10930c25fab687ce9446a19d6697b95f))
* **deps:** открывать репозиторий без плагина и устаревших зависимостей D-Bus ([5d1c137](https://github.com/zeroscrypt/QuiTa/commit/5d1c137773ae551e3444dfb267fc208d7f80e90c))
* **deps:** устранить семь предупреждений Dependabot и убрать исключения RustSec ([9c17717](https://github.com/zeroscrypt/QuiTa/commit/9c17717ad2131aa1460c3e1cb83291d215d472c6))
* **dnd:** исключить изменение порядка по индексам поиска ([fbcbb86](https://github.com/zeroscrypt/QuiTa/commit/fbcbb86f40eec7b8b5dd565d5184d2c26618c86d))
* **install:** декодировать подписи Tauri перед проверкой minisign ([1c317bf](https://github.com/zeroscrypt/QuiTa/commit/1c317bf3db9c99c6cea34466114e3b3ae349fad9))
* **updater:** повторно предложить обновление при смене версии ([1fdd689](https://github.com/zeroscrypt/QuiTa/commit/1fdd68960d7b0cf639ae264d6231ae0f86ba5d1f))
* **вкладки:** завершать предыдущее удаление при смене уведомления ([ffcc4fd](https://github.com/zeroscrypt/QuiTa/commit/ffcc4fd05daee18fa3b38e7a71ce86a5616c4788))
* **вкладки:** остановить таймер при отмене и отклонять устаревшие удаления ([b9a9d44](https://github.com/zeroscrypt/QuiTa/commit/b9a9d44f12d97b985e293c63e5a824c3c75b3b62))
* **импорт:** защитить локальные задачи от удаления вкладки из снимка ([6f4cd58](https://github.com/zeroscrypt/QuiTa/commit/6f4cd587e414714fc256cd9529edc9239bbbebde))
* **импорт:** применять вкладки, задачи и настройки одной транзакцией ([46bdc4d](https://github.com/zeroscrypt/QuiTa/commit/46bdc4dd901f79e3e1bbf4b751f1ae9690af8f49))
* **импорт:** принимать однострочный JSON и проверять версию формата ([6b10c12](https://github.com/zeroscrypt/QuiTa/commit/6b10c1213749a3b7a9d6c35052902b7addd19071))
* **импорт:** сохранять двухуровневое дерево и вкладку родителя ([d9fb787](https://github.com/zeroscrypt/QuiTa/commit/d9fb787a308bf3b8c5a9995cb47ae71a3839e162))
* **корзина:** обновлять дерево и вкладки после восстановления задачи ([8b948bb](https://github.com/zeroscrypt/QuiTa/commit/8b948bbae9ef17116d27432af3bb58c98952604a))
* **корзина:** сохранять активные подзадачи при импорте и очистке ([8599526](https://github.com/zeroscrypt/QuiTa/commit/8599526be8a9c780f58737109d04257a9e33f51e))
* **настройки:** показывать ошибку записи и возвращать сохранённые значения ([460ae1d](https://github.com/zeroscrypt/QuiTa/commit/460ae1dde37c0ca4bd6be0547d0d00ecb1a41958))
* **поиск:** обновлять выдачу после изменений задач ([4fcf009](https://github.com/zeroscrypt/QuiTa/commit/4fcf00943b9eb3af24f927295589f113f9be20fd))
* **список:** игнорировать устаревшие ответы при смене вкладки ([2cf0b61](https://github.com/zeroscrypt/QuiTa/commit/2cf0b61e0229d3aff6edda8f5b0a43d5e1aa6695))
* **сроки:** находить ближайшее 29 февраля ([0154d70](https://github.com/zeroscrypt/QuiTa/commit/0154d703be0ab6e1a62bd62e2220ffc01d52a9cd))
* **сроки:** распознавать все родовые формы следующего дня недели ([f394197](https://github.com/zeroscrypt/QuiTa/commit/f394197a062d101cee3d81c071479b959df441f8))
* **сроки:** сохранять исходные индексы Unicode при разборе названия ([f0692f2](https://github.com/zeroscrypt/QuiTa/commit/f0692f2cabd6854c7456409b1fb0471e97996c35))
* **сроки:** сохранять номера версий программ в названиях ([ed3f932](https://github.com/zeroscrypt/QuiTa/commit/ed3f93291e28600349755e66201e1ef0169adc33))
* **сроки:** сохранять срок и название задачи одним INSERT ([93cac5c](https://github.com/zeroscrypt/QuiTa/commit/93cac5c58d04daf1dc2f1b4d757c8e276c3951b4))
* **фильтр:** сразу скрывать неактуальные задачи ([5419f5c](https://github.com/zeroscrypt/QuiTa/commit/5419f5c9274cfa33e28c627d987e16ef70eca5de))


### Производительность

* **db:** загружать деревья задач за два запроса вместо N+1 ([b4c24c5](https://github.com/zeroscrypt/QuiTa/commit/b4c24c5e0f31697dde471ebf4fd9cef4bebdb90d))
* **сроки:** компилировать правила разбора один раз ([6bda665](https://github.com/zeroscrypt/QuiTa/commit/6bda665a06933635bf3a8903290495be722c7eb3))


### Рефакторинг

* **db:** разделить поиск, вкладки, корзину, импорт и настройки ([f3d2a00](https://github.com/zeroscrypt/QuiTa/commit/f3d2a00fcd72eabf9274c4dd64311f98141d824d))
* **ui:** выделить управление отменой и убрать лишний динамический импорт ([a930a6d](https://github.com/zeroscrypt/QuiTa/commit/a930a6d2688eaf8ffda7bbe3081163237a17816e))
* **ui:** отделить состояние поиска и корзины от списка задач ([edac4b7](https://github.com/zeroscrypt/QuiTa/commit/edac4b7fb34a11f5d259c340fa972f49a2f04a88))

## [1.10.0](https://github.com/zeroscrypt/QuiTa/compare/v1.9.0...v1.10.0) (2026-10-22)


### Новое

* **сроки:** естественно-языковые даты в названии задачи ([#54](https://github.com/zeroscrypt/QuiTa/issues/54)) ([19f62de](https://github.com/zeroscrypt/QuiTa/commit/19f62de0da4bcb334aac6dd5bfa3ea3d59f73910))

## [1.9.0](https://github.com/zeroscrypt/QuiTa/compare/v1.8.0...v1.9.0) (2026-10-22)


### Новое

* **база:** резервные копии с ротацией, по настройке ([#52](https://github.com/zeroscrypt/QuiTa/issues/52)) ([fde950a](https://github.com/zeroscrypt/QuiTa/commit/fde950a9be6feaa8f2f9f31492c5df935360d3ca))

## [1.8.0](https://github.com/zeroscrypt/QuiTa/compare/v1.7.1...v1.8.0) (2026-10-22)


### Новое

* **обновления:** повторная проверка раз в 24 часа, пока окно открыто ([#50](https://github.com/zeroscrypt/QuiTa/issues/50)) ([a89d00e](https://github.com/zeroscrypt/QuiTa/commit/a89d00e35f1ec39e6658a014d5462040a3ba4b5a))

## [1.7.1](https://github.com/zeroscrypt/QuiTa/compare/v1.7.0...v1.7.1) (2026-10-22)


### Исправлено

* **настройки:** вкладки не переносят подписи ([#48](https://github.com/zeroscrypt/QuiTa/issues/48)) ([5ab413d](https://github.com/zeroscrypt/QuiTa/commit/5ab413d1f545ba576088ceec051df035bbaf13bc))

## [1.7.0](https://github.com/zeroscrypt/QuiTa/compare/v1.6.1...v1.7.0) (2026-10-22)


### Новое

* **настройки:** вкладка «О программе» и галочка автообновления ([#46](https://github.com/zeroscrypt/QuiTa/issues/46)) ([755101b](https://github.com/zeroscrypt/QuiTa/commit/755101b859e165fcd861328800a318ade95d8b66))

## [1.6.1](https://github.com/zeroscrypt/QuiTa/compare/v1.6.0...v1.6.1) (2026-10-22)


### Исправлено

* **интерфейс:** отметка «не актуальная» белым крестом на красной заливке ([#44](https://github.com/zeroscrypt/QuiTa/issues/44)) ([a4f1c64](https://github.com/zeroscrypt/QuiTa/commit/a4f1c646a343f9ad3b84e37f9e9dbfe7443d12be))

## [1.6.0](https://github.com/zeroscrypt/QuiTa/compare/v1.5.1...v1.6.0) (2026-10-22)


### Новое

* **задачи:** статус «Не актуальная» ([#42](https://github.com/zeroscrypt/QuiTa/issues/42)) ([66583f1](https://github.com/zeroscrypt/QuiTa/commit/66583f1908b2c0bb8dce3d524639f7d17aa07d9f))

## [1.5.1](https://github.com/zeroscrypt/QuiTa/compare/v1.5.0...v1.5.1) (2026-10-22)


### Исправлено

* **выпуск:** манифест обновления собирается из подписей заново ([#40](https://github.com/zeroscrypt/QuiTa/issues/40)) ([75e09cd](https://github.com/zeroscrypt/QuiTa/commit/75e09cd436a4a7586e0b56b19da72e37ea08840f))

## [1.5.0](https://github.com/zeroscrypt/QuiTa/compare/v1.4.1...v1.5.0) (2026-10-17)


### Новое

* **настройки:** полный список горячих клавиш в секции «Горячая клавиша» ([#36](https://github.com/zeroscrypt/QuiTa/issues/36)) ([33a0281](https://github.com/zeroscrypt/QuiTa/commit/33a02818b811531126ae8703f98c5fb452a8b1d5))

## [1.4.1](https://github.com/zeroscrypt/QuiTa/compare/v1.4.0...v1.4.1) (2026-10-16)


### Исправлено

* **выпуск:** слияние релизного PR нужно повторить, GitHub не успевает ([#34](https://github.com/zeroscrypt/QuiTa/issues/34)) ([16e6426](https://github.com/zeroscrypt/QuiTa/commit/16e64264378f88d96df5586cd915c619bf73c648))

## [1.4.0](https://github.com/zeroscrypt/QuiTa/compare/v1.3.2...v1.4.0) (2026-10-16)


### Новое

* **клавиши:** ⌘T новая вкладка, ⌘F поиск, ⌘S настройки ([#31](https://github.com/zeroscrypt/QuiTa/issues/31)) ([f14495d](https://github.com/zeroscrypt/QuiTa/commit/f14495d5ac30d56667991461c65ed80b72c2f7b0))


### Исправлено

* **выпуск:** прогон может и создать релиз, и открыть следующий ([#33](https://github.com/zeroscrypt/QuiTa/issues/33)) ([2d9f199](https://github.com/zeroscrypt/QuiTa/commit/2d9f19905ecd24d49ed6a20b137ab12c3b7fddbd))

## [1.3.2](https://github.com/zeroscrypt/QuiTa/compare/v1.3.1...v1.3.2) (2026-10-16)


### Исправлено

* **корзина:** предел держится на каждом пути в корзину, а не на одном ([#29](https://github.com/zeroscrypt/QuiTa/issues/29)) ([b9bb8ae](https://github.com/zeroscrypt/QuiTa/commit/b9bb8ae5402643d5a7489783ded4dd6707908194))

## [1.3.1](https://github.com/zeroscrypt/QuiTa/compare/v1.3.0...v1.3.1) (2026-10-16)


### Исправлено

* **выпуск:** сторож ждёт релиз, а не требует его через две секунды ([#27](https://github.com/zeroscrypt/QuiTa/issues/27)) ([47ea3a1](https://github.com/zeroscrypt/QuiTa/commit/47ea3a191634ce0736e3b47f2e5af26843696695))

## [1.3.0](https://github.com/zeroscrypt/QuiTa/compare/v1.2.2...v1.3.0) (2026-10-16)


### Новое

* **корзина:** срок хранения — отдельная настройка, по умолчанию выключенная ([#26](https://github.com/zeroscrypt/QuiTa/issues/26)) ([a0dd471](https://github.com/zeroscrypt/QuiTa/commit/a0dd47190c5804fff89e47658ec26286fb0acd91))


### Исправлено

* **корзина:** таймер завершённых больше не уносит незавершённую работу ([#23](https://github.com/zeroscrypt/QuiTa/issues/23)) ([ab3c305](https://github.com/zeroscrypt/QuiTa/commit/ab3c30503e433fc69c49bab7ecddb1d6514d8e12))

## [1.2.2](https://github.com/zeroscrypt/QuiTa/compare/v1.2.1...v1.2.2) (2026-10-16)


### Новое

* корзина держит ограниченное число задач и говорит, что вытеснила ([8f060c9](https://github.com/zeroscrypt/QuiTa/commit/8f060c912841650f7d89c5318999e8171d559976))
* Escape разворачивает слои по одному, фокус возвращается на ввод ([e26fa9f](https://github.com/zeroscrypt/QuiTa/commit/e26fa9fac6dd67ef4c3e40c1c83626e75a440632))
* переключение вкладок цифрами с фокусом на поле ввода ([262ce19](https://github.com/zeroscrypt/QuiTa/commit/262ce194fcdf1f5749cc03c02d4f2e1d29d0858a))
* установщик проверяет подпись, а не только сумму ([57d42fa](https://github.com/zeroscrypt/QuiTa/commit/57d42faaa870f0e44c88f2fdecb35edefe3632dd))
* фокус не уходит из диалога ([cd883c2](https://github.com/zeroscrypt/QuiTa/commit/cd883c22ba9124825d35c5ced00c175442cb9a41))
* меню и частично выполненные задачи доступны с клавиатуры ([1e97f15](https://github.com/zeroscrypt/QuiTa/commit/1e97f1546dd85b6e5dfea4251bcbc30c6fea70cd))

### Исправлено

* кнопка «Отмена» закрывает диалог удаления вкладки ([52ec2d8](https://github.com/zeroscrypt/QuiTa/commit/52ec2d895a7c828a31072bbf82feac06d650c17d))
* корзина показывает настоящее число и достаёт всё, что в ней есть ([07f954a](https://github.com/zeroscrypt/QuiTa/commit/07f954aae945c0b438f2866be2f48e79c86e52ed))
* отказы интерфейса больше не остаются без объяснения ([d89ea3a](https://github.com/zeroscrypt/QuiTa/commit/d89ea3a3a99fdfe347152e8e3a1dabbc03aa0e31))
* три способа потерять задачу из вида ([b8effd2](https://github.com/zeroscrypt/QuiTa/commit/b8effd27ced229aa0d976725577333124d152a81))
* контекстное меню задачи больше не падает ([e1e498f](https://github.com/zeroscrypt/QuiTa/commit/e1e498fac591eeecb016d799cd5efa2cc48086f1))
* токен в CI ограничен правами на чтение ([1967f01](https://github.com/zeroscrypt/QuiTa/commit/1967f01712a626ee8682f4917a956b9af831bd97))

## [1.2.1](https://github.com/zeroscrypt/QuiTa/compare/v1.2.0...v1.2.1) (2026-10-15)


### Исправлено

* **security:** релизный PR сливается только тот, что открыл Release Please ([8336ddf](https://github.com/zeroscrypt/QuiTa/commit/8336ddf7df84869ae608776d60224a7dde978b90))
* **tabs:** диалог удаления вкладки не открывался вовсе ([1fda14f](https://github.com/zeroscrypt/QuiTa/commit/1fda14f01810d1c3b08de6e5808c9b1f969ebede))
* дыры, найденные сквозной проверкой релиза и кода ([f497370](https://github.com/zeroscrypt/QuiTa/commit/f497370dd9af3302eb72660e34d668a081357004))

## [1.2.0](https://github.com/zeroscrypt/QuiTa/compare/v1.1.0...v1.2.0) (2026-10-15)


### Новое

* **tabs:** удаление вкладки уносит её задачи в корзину и отменяется ([054dbd9](https://github.com/zeroscrypt/QuiTa/commit/054dbd94db57d80ceed72e9b7d2000435a7ca1ea))


### Исправлено

* **install:** установщик разбирает причины отказа, а не сообщает код ([e6c6baa](https://github.com/zeroscrypt/QuiTa/commit/e6c6baa50e1ea3c22bb3c5e0194af9a518cbd087))
* **search:** поиск находит кириллицу в любом регистре ([d0f1b39](https://github.com/zeroscrypt/QuiTa/commit/d0f1b39db2e019cdce6b78f41abca90407938a46))
* **shortcut:** Ctrl+Alt+Q на Linux вместо Win+Alt+Q ([b991f4b](https://github.com/zeroscrypt/QuiTa/commit/b991f4b6292b616c33f2a1538c8a700c897841cd))
* **shortcut:** Win+Alt+Q на Windows и Linux, подпись из бэкенда ([b1c4f04](https://github.com/zeroscrypt/QuiTa/commit/b1c4f04a6cad375f3ef5598b7078ddce51009ac7))
* **shortcut:** занятая клавиша не должна мешать запуску ([58d8efe](https://github.com/zeroscrypt/QuiTa/commit/58d8efe4558d4420d10e3a8d06319c87f951dbbd))
* **tray:** цвет значка по теме, а не чёрный всегда ([dbbb14e](https://github.com/zeroscrypt/QuiTa/commit/dbbb14e1a87aa1e3f28f8302827ba746ced0717d))
* **window:** разворот по высоте больше не уводит окно за экран ([080c165](https://github.com/zeroscrypt/QuiTa/commit/080c165b0f4e6d2d8b6a23d9b6a93a283ae0270f))

## [1.1.0](https://github.com/zeroscrypt/QuiTa/compare/QuiTa-v1.0.4...QuiTa-v1.1.0) (2026-10-15)


### Новое

* **ci:** релиз на Release Please вместо подъёма при каждом слиянии ([50ce594](https://github.com/zeroscrypt/QuiTa/commit/50ce594e7b4f05c83e6fcaa6ac7c5adbed7fbc88))


### Исправлено

* **ci:** разрешить Actions создавать pull request и чинить Cargo.toml ([2008b9e](https://github.com/zeroscrypt/QuiTa/commit/2008b9e6f3c609cbfa8908127b85e84315e034d5))
* **update:** надпись о новой версии в «О программе» была не кнопкой ([102b858](https://github.com/zeroscrypt/QuiTa/commit/102b8588862604e6c790fd99db1543b82d0ebef1))
