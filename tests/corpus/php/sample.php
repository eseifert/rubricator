<!DOCTYPE html>
<html><body>
<?php
// A sample that tries the corners of PHP.
declare(strict_types=1);
namespace App\Models;

use Illuminate\Support\Str as S;

#[Attribute]
final class User extends Model implements \JsonSerializable
{
    public const MAX = 0x1F;
    private ?string $name = null;
    protected static array $cache = [];

    public function __construct(private readonly int $id = 1) {}

    public function greet(string $who = "world"): string
    {
        $s = "Hello, {$who} and $this->name and ${who}!\n";
        $t = 'single \'quoted\'';
        $h = <<<EOT
        Heredoc $who {$this->id}
        EOT;
        $n = <<<'NOW'
        Nowdoc $raw
        NOW;
        $f = fn($x) => $x * 2 ** 3;
        $arr = array_map($f, [1, 2.5, 1e3, 0b101, 0o17]);
        foreach ($arr as $k => $v) { if ($v === null || !isset($v)) continue; }
        echo strlen($s), count($arr), PHP_EOL;
        return match (true) { $this->id > 0 => $s, default => $t . $h . $n };
    }
}
?>
<p><?= htmlspecialchars($title) ?></p>
</body></html>
