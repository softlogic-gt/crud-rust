<?php

// Helpers shared by the cases. Cases run against the throwaway MySQL that run.sh starts, over a unix socket, so the container needs no network.
// Cases load them with `require_once dirname(__DIR__) . '/lib.php';`. Add the package's own helpers below.

use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Schema;

function parity_connect($app): void
{
    $app['config']->set('database.default', 'mysql');
    $app['config']->set('database.connections.mysql', [
        'driver'    => 'mysql',
        'unix_socket' => getenv('PARITY_DB_SOCKET'),
        'database'  => 'parity',
        'username'  => 'root',
        'password'  => 'password',
        'charset'   => 'utf8mb4',
        'collation' => 'utf8mb4_unicode_ci',
        'prefix'    => '',
        'strict'    => true,
    ]);
    DB::purge('mysql');

    foreach (DB::select('SHOW FULL TABLES') as $row) {
        $name = array_values((array) $row)[0];
        Schema::disableForeignKeyConstraints();
        Schema::drop($name);
        Schema::enableForeignKeyConstraints();
    }
}

// What `laravel new` creates: the table cancerbero's migrations hang off.
function parity_create_users(): void
{
    Schema::create('users', function ($table) {
        $table->id();
        $table->string('name');
        $table->string('email')->unique();
        $table->timestamp('email_verified_at')->nullable();
        $table->string('password');
        $table->rememberToken();
        $table->timestamps();
    });
}

function parity_migrate($app, string $path): void
{
    $app['migration.repository']->createRepository();
    $app['migrator']->run([$path]);
}

// Columns, indexes and foreign keys of a table, as MySQL reports them.
function parity_describe(string $table): array
{
    $columns = DB::select(
        'SELECT column_name, column_type, is_nullable, column_default, extra, character_set_name, collation_name
         FROM information_schema.columns WHERE table_schema = DATABASE() AND table_name = ? ORDER BY ordinal_position',
        [$table]
    );
    $indexes = DB::select(
        'SELECT index_name, non_unique, GROUP_CONCAT(column_name ORDER BY seq_in_index) AS columns_
         FROM information_schema.statistics WHERE table_schema = DATABASE() AND table_name = ?
         GROUP BY index_name, non_unique ORDER BY index_name',
        [$table]
    );
    $foreign = DB::select(
        'SELECT k.constraint_name, GROUP_CONCAT(k.column_name ORDER BY k.ordinal_position) AS columns_,
                k.referenced_table_name, GROUP_CONCAT(k.referenced_column_name ORDER BY k.ordinal_position) AS referenced_,
                r.update_rule, r.delete_rule
         FROM information_schema.key_column_usage k
         JOIN information_schema.referential_constraints r
           ON r.constraint_schema = k.constraint_schema AND r.constraint_name = k.constraint_name
         WHERE k.table_schema = DATABASE() AND k.table_name = ? AND k.referenced_table_name IS NOT NULL
         GROUP BY k.constraint_name, k.referenced_table_name, r.update_rule, r.delete_rule ORDER BY k.constraint_name',
        [$table]
    );

    return [
        'columns' => array_map(fn ($c) => [
            'name'      => $c->column_name ?? $c->COLUMN_NAME,
            'type'      => $c->column_type ?? $c->COLUMN_TYPE,
            'nullable'  => ($c->is_nullable ?? $c->IS_NULLABLE) === 'YES',
            'default'   => $c->column_default ?? $c->COLUMN_DEFAULT,
            'extra'     => $c->extra ?? $c->EXTRA,
            'collation' => $c->collation_name ?? $c->COLLATION_NAME,
        ], $columns),
        'indexes' => array_map(fn ($i) => [
            'name'    => $i->index_name ?? $i->INDEX_NAME,
            'unique'  => ($i->non_unique ?? $i->NON_UNIQUE) == 0,
            'columns' => explode(',', $i->columns_),
        ], $indexes),
        'foreign_keys' => array_map(fn ($f) => [
            'name'       => $f->constraint_name ?? $f->CONSTRAINT_NAME,
            'columns'    => explode(',', $f->columns_),
            'references' => ($f->referenced_table_name ?? $f->REFERENCED_TABLE_NAME) . '(' . $f->referenced_ . ')',
            'on_update'  => $f->update_rule ?? $f->UPDATE_RULE,
            'on_delete'  => $f->delete_rule ?? $f->DELETE_RULE,
        ], $foreign),
        'create' => array_values((array) DB::selectOne("SHOW CREATE TABLE `$table`"))[1],
    ];
}

// ---------------------------------------------------------------------------------------------
// The fixed dataset every case runs against, and the Eloquent models the controllers are built on.
// ---------------------------------------------------------------------------------------------

function parity_define_models(): void
{
    if (class_exists('ParityClient', false)) {
        return;
    }

    eval('
        class ParityCountry extends Illuminate\\Database\\Eloquent\\Model {
            protected $table = "countries";
            public $timestamps = false;
            protected $guarded = [];
        }
        class ParityTag extends Illuminate\\Database\\Eloquent\\Model {
            protected $table = "tags";
            public $timestamps = false;
            protected $guarded = [];
        }
        class ParityClient extends Illuminate\\Database\\Eloquent\\Model {
            protected $table = "clients";
            public $timestamps = false;
            protected $fillable = ["name", "country_id", "active", "balance", "opens_at", "registered_at", "born_on", "secret", "notes"];
            public function country() { return $this->belongsTo(ParityCountry::class, "country_id"); }
            public function tags() { return $this->belongsToMany(ParityTag::class, "client_tag", "client_id", "tag_id"); }
            public function fetchTags() { return ParityTag::orderBy("id")->get(); }
            public function fetchTagsColumn() { return "name"; }
        }
        class ParityCrud extends Csgt\\Crud\\CrudController {
            public $declare;
            public function setup(Illuminate\\Http\\Request $request) { ($this->declare)($this, $request); }
            public function state($property) {
                $reflection = new ReflectionProperty(Csgt\\Crud\\CrudController::class, $property);
                $reflection->setAccessible(true);
                return $reflection->getValue($this);
            }
            public function privately($method, array $arguments = []) {
                $reflection = new ReflectionMethod(Csgt\\Crud\\CrudController::class, $method);
                $reflection->setAccessible(true);
                return $reflection->invokeArgs($this, $arguments);
            }
        }
    ');
}

// An empty database with the dataset's tables, loaded.
function parity_dataset($app): void
{
    parity_connect($app);
    parity_define_models();

    Schema::create('countries', function ($table) {
        $table->id();
        $table->string('name');
    });
    Schema::create('tags', function ($table) {
        $table->id();
        $table->string('name');
    });
    Schema::create('clients', function ($table) {
        $table->id();
        $table->string('name');
        $table->unsignedBigInteger('country_id')->nullable();
        $table->boolean('active')->default(true);
        $table->decimal('balance', 10, 2)->default(0);
        $table->time('opens_at')->nullable();
        $table->dateTime('registered_at')->nullable();
        $table->date('born_on')->nullable();
        $table->string('secret')->nullable();
        $table->text('notes')->nullable();
    });
    Schema::create('client_tag', function ($table) {
        $table->unsignedBigInteger('client_id');
        $table->unsignedBigInteger('tag_id');
    });

    DB::table('countries')->insert([['name' => 'Guatemala'], ['name' => 'Mexico'], ['name' => 'Belize']]);
    DB::table('tags')->insert([['name' => 'vip'], ['name' => 'new'], ['name' => 'late']]);
    DB::table('clients')->insert([
        ['name' => 'Acme',      'country_id' => 1,    'active' => 1, 'balance' => '100.50',  'opens_at' => '08:00:00', 'registered_at' => '2026-01-05 10:00:00', 'born_on' => '1990-03-04', 'secret' => 's1'],
        ['name' => 'Beta Corp', 'country_id' => 2,    'active' => 0, 'balance' => '0.00',    'opens_at' => null,       'registered_at' => '2026-02-10 12:30:00', 'born_on' => null,         'secret' => null],
        ['name' => 'Cielo',     'country_id' => 1,    'active' => 1, 'balance' => '2500.00', 'opens_at' => '09:30:00', 'registered_at' => null,                  'born_on' => '1985-12-31', 'secret' => 's3'],
        ['name' => 'Delta',     'country_id' => null, 'active' => 1, 'balance' => '10.00',   'opens_at' => null,       'registered_at' => '2026-03-01 00:00:00', 'born_on' => null,         'secret' => null],
        ['name' => 'Eco {{ x }}', 'country_id' => 3,  'active' => 1, 'balance' => '5.25',    'opens_at' => null,       'registered_at' => '2026-03-02 08:15:00', 'born_on' => null,         'secret' => null],
        ['name' => 'Fenix',     'country_id' => 2,    'active' => 0, 'balance' => '75.00',   'opens_at' => null,       'registered_at' => '2026-03-03 23:59:59', 'born_on' => null,         'secret' => null],
        ['name' => 'Gamma',     'country_id' => 1,    'active' => 1, 'balance' => '1.00',    'opens_at' => null,       'registered_at' => '2026-03-04 01:02:03', 'born_on' => null,         'secret' => null],
    ]);
    DB::table('client_tag')->insert([
        ['client_id' => 1, 'tag_id' => 1], ['client_id' => 1, 'tag_id' => 2],
        ['client_id' => 2, 'tag_id' => 3],
        ['client_id' => 3, 'tag_id' => 1], ['client_id' => 3, 'tag_id' => 2], ['client_id' => 3, 'tag_id' => 3],
    ]);
}

// A controller whose setup() runs `$declare($crud, $request)`.
function parity_crud(callable $declare): ParityCrud
{
    $crud = new ParityCrud();
    $crud->declare = $declare;

    return $crud;
}

// The fields a typical clients screen declares.
function parity_declare_clients($crud): void
{
    $crud->setModel(new ParityClient());
    $crud->setTitle('Clients');
    $crud->setField(['field' => 'id', 'name' => 'Id']);
    $crud->setField(['field' => 'name', 'name' => 'Name']);
    $crud->setField(['field' => 'country.name AS country_name', 'name' => 'Country']);
    $crud->setField(['field' => 'tags', 'name' => 'Tags', 'type' => 'multi']);
    $crud->setField(['field' => 'CONCAT(name, id) AS composed', 'name' => 'Composed', 'editable' => false]);
    $crud->setField(['field' => 'active', 'name' => 'Active', 'type' => 'bool']);
    $crud->setField(['field' => 'balance', 'name' => 'Balance', 'type' => 'numeric', 'decimals' => 2]);
    $crud->setField(['field' => 'registered_at', 'name' => 'Created', 'type' => 'datetime', 'editable' => false]);
}

function parity_post(string $uri, array $input = []): Illuminate\Http\Request
{
    return Illuminate\Http\Request::create($uri, 'POST', $input);
}

// The JSON a controller action answered, decoded.
function parity_json($response)
{
    return json_decode($response->getContent(), true);
}
