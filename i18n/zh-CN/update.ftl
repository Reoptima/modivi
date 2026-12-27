update-note = { $beta ->
        [0] Modivi 出新版本了：{ $version }
       *[other] Modivi 出测试版了：{ $version }
    }

update-note-open = 新内容
update-note-compact =
    { $note }
    { $button }

update-note-getting = 正在下载 Modivi { $version }…… { $percent }%

update-note-ready = Modivi { $version } 已下载并检查过

update-window = { $beta ->
        [0] Modivi 新版本：{ $version }
       *[other] Modivi 新测试版：{ $version }
    }

update-window-have = 你现在用的是 { $version }。

update-kicker = { $beta ->
        [0] 版本 { $version }
       *[other] 测试版 { $version }
    }

update-news-none = 这里没有写改了什么。

update-go = 更新
    .tip = 我会从 GitHub 下载新版本，检查它是否完整，再换掉现在这个。在新版本启动之前，现在这个会一直保留。

update-later = 以后再说

update-page = GitHub 上的页面
    .tip = 在 GitHub 网站上打开这个版本

update-beta = 这是测试版：差不多做好了，但可能有错误。如果出了问题，可以从 GitHub 下载之前的版本。

update-no-file = 这里没有适合你系统的现成文件。可以去 GitHub 上的页面下载。

update-getting = 已下载 { $done }，共 { $total }

update-cancel = { common-stop }

update-ready = 好了：Modivi { $version } 已放好并检查过。现在重启吗？

update-ready-later = 如果现在不重启，下次打开 Modivi 时会自动用这个版本。

update-restart = 重启
    .busy = 请等改动完成

update-not-now = { update-later }

update-restarting = 正在打开 Modivi { $version }……

update-error-answer = GitHub 的回答我看不懂

update-error-busy = GitHub 让我们等一等：这台电脑现在问得太多了。请一小时后再试

update-error-sums = 这个版本没有用来检查文件的清单，没检查过的文件我不会放进去

update-error-damaged = 下载的文件和 GitHub 上的不一致：下载途中损坏了。我什么都没改

update-error-folder = 我没有权限修改 Modivi 所在文件夹里的文件。请从 GitHub 上的页面下载需要的版本，换掉现在这个

update-error-start = 下载的版本没能启动，所以我换回了原来的版本

update-error-start-file = 下载的版本没能启动。原来的版本在这里：{ $file }。把它名字里的“.old”删掉，就能再用了

update-done = 好了：现在是 Modivi { $version }

update-news-kicker = { $version } 的新内容

update-news-title = Modivi 的新内容

update-news-again = 以后可以在设置里再次打开这篇文章。

update-news-ok = 知道了

update-back-title = 回到稳定版 { $version } 吗？
update-back-stays = 模组、世界、设置和副本都保持原样。“{ history-title }”里的每项更改，在 { $version } 里也能撤销。
update-back-not = 只有测试版才有的功能，{ $version } 里没有。你用它们做过的事会保留；等新的稳定版出来，那些按钮和页面就会回来。
update-back-queue = 请先完成或放弃还在排队的更改：{ $version } 可能看不懂它们。
update-back-go = 回到 { $version }
    .tip = 我会从 GitHub 下载它，检查文件完整，再换掉现在这个。在它启动之前，现在这个会一直留着。

update-section = Modivi 更新

update-auto = 有新版本 Modivi 时告诉我

update-auto-hint = 我每天问一次 GitHub 有没有出新版本。只有你自己点“更新”时我才会下载。

update-betas = 也提示 Modivi 的测试版
update-betas-hint = 测试版差不多做好了，但可能有错误。不勾选时，我只提示稳定版。
update-betas-stays = 在更新的稳定版出来之前，Modivi 会一直停在这个测试版。
update-back = 回到稳定版 { $version }
    .tip = 先告诉你会有什么变化，再问你
update-back-any = 回到稳定版

update-version = { $beta ->
        [0] 你现在的版本是 { $version }。
       *[other] 你现在用的是测试版 { $version }。
    }

# In the side menu (its name for a screen reader, and the tip) and at the end of «Ещё»: a button. $version: "0.1.1"; $beta: 1 for a beta.
update-line = { $beta ->
        [0] Modivi 版本：{ $version }
       *[other] Modivi 版本：{ $version }（测试版）
    }
    .tip = 打开“{ update-section }”
update-check = 现在检查
    .tip = 问问 GitHub 有没有新版本

update-found = { $beta ->
        [0] 出了 { $version } 版本：看看新内容
       *[other] 出了测试版 { $version }：看看新内容
    }

update-latest = 你用的是最新版本。

update-latest-stable = 还没有更新的稳定版。

update-news-open = { $version } 版的新内容

update-check-failed = 没能检查：{ $error }
