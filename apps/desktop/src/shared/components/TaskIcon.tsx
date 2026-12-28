import {
  Activity,
  AlarmClock,
  Anchor,
  Apple,
  AtSign,
  BadgeDollarSign,
  Banknote,
  Bath,
  Bed,
  Bell,
  Bike,
  Book,
  BookMarked,
  BookOpen,
  Bookmark,
  Bot,
  Braces,
  Brain,
  BrainCircuit,
  Briefcase,
  Bug,
  Building2,
  Bus,
  Calculator,
  Calendar,
  Camera,
  Car,
  Cat,
  ChartColumn,
  ChartLine,
  ChartPie,
  Check,
  Circle,
  CircleCheck,
  CircleDollarSign,
  Clapperboard,
  Clipboard,
  Clock,
  Code,
  Coffee,
  Compass,
  CookingPot,
  Cpu,
  Crown,
  Database,
  Dices,
  Dog,
  Drama,
  Dumbbell,
  Factory,
  FileText,
  Film,
  Flag,
  Flame,
  FlaskConical,
  Flower2,
  Folder,
  Footprints,
  Fuel,
  Gamepad2,
  Gem,
  Gift,
  GitBranch,
  GitPullRequest,
  Globe,
  Goal,
  GraduationCap,
  Guitar,
  Hammer,
  HandCoins,
  Handshake,
  Hash,
  Headphones,
  Heart,
  HeartPulse,
  Hexagon,
  Hotel,
  Hourglass,
  House,
  Image,
  Kanban,
  Lamp,
  Landmark,
  Languages,
  Laptop,
  Leaf,
  Library,
  Lightbulb,
  ListTodo,
  Luggage,
  Mail,
  Map,
  MapPin,
  Medal,
  Megaphone,
  MessagesSquare,
  Mic,
  Microscope,
  Monitor,
  Moon,
  Mountain,
  Music,
  Navigation,
  Network,
  Notebook,
  NotebookPen,
  Palette,
  PawPrint,
  Pencil,
  Phone,
  PiggyBank,
  Pill,
  Plane,
  Podcast,
  Popcorn,
  Presentation,
  Puzzle,
  Radio,
  Receipt,
  Recycle,
  Rocket,
  Salad,
  Scale,
  School,
  Search,
  Server,
  Settings,
  Ship,
  Shirt,
  ShoppingBag,
  ShoppingCart,
  Smile,
  Sofa,
  Sparkles,
  Speech,
  SprayCan,
  Square,
  SquareCode,
  Star,
  Stethoscope,
  Store,
  Sun,
  Sunrise,
  Target,
  Tent,
  Terminal,
  Thermometer,
  Timer,
  TrainFront,
  TrendingUp,
  Triangle,
  Trophy,
  Tv,
  Users,
  Utensils,
  Video,
  Wallet,
  WashingMachine,
  Weight,
  Workflow,
  Wrench,
  Zap,
} from "lucide-react";

export function TaskIcon({ name, className }: { name: string; className?: string }) {
  switch (name) {
    case "code":
      return <Code className={className} />;
    case "terminal":
      return <Terminal className={className} />;
    case "laptop":
      return <Laptop className={className} />;
    case "monitor":
      return <Monitor className={className} />;
    case "database":
      return <Database className={className} />;
    case "server":
      return <Server className={className} />;
    case "git-branch":
      return <GitBranch className={className} />;
    case "git-pull-request":
      return <GitPullRequest className={className} />;
    case "bug":
      return <Bug className={className} />;
    case "braces":
      return <Braces className={className} />;
    case "cpu":
      return <Cpu className={className} />;
    case "network":
      return <Network className={className} />;
    case "briefcase":
      return <Briefcase className={className} />;
    case "presentation":
      return <Presentation className={className} />;
    case "brain-circuit":
      return <BrainCircuit className={className} />;
    case "square-code":
      return <SquareCode className={className} />;
    case "bot":
      return <Bot className={className} />;
    case "workflow":
      return <Workflow className={className} />;
    case "kanban":
      return <Kanban className={className} />;
    case "list-todo":
      return <ListTodo className={className} />;
    case "graduation-cap":
      return <GraduationCap className={className} />;
    case "book":
      return <Book className={className} />;
    case "book-open":
      return <BookOpen className={className} />;
    case "library":
      return <Library className={className} />;
    case "languages":
      return <Languages className={className} />;
    case "notebook":
      return <Notebook className={className} />;
    case "pencil":
      return <Pencil className={className} />;
    case "school":
      return <School className={className} />;
    case "calculator":
      return <Calculator className={className} />;
    case "microscope":
      return <Microscope className={className} />;
    case "flask-conical":
      return <FlaskConical className={className} />;
    case "brain":
      return <Brain className={className} />;
    case "lightbulb":
      return <Lightbulb className={className} />;
    case "headphones":
      return <Headphones className={className} />;
    case "speech":
      return <Speech className={className} />;
    case "notebook-pen":
      return <NotebookPen className={className} />;
    case "book-marked":
      return <BookMarked className={className} />;
    case "dumbbell":
      return <Dumbbell className={className} />;
    case "heart":
      return <Heart className={className} />;
    case "heart-pulse":
      return <HeartPulse className={className} />;
    case "activity":
      return <Activity className={className} />;
    case "bike":
      return <Bike className={className} />;
    case "footprints":
      return <Footprints className={className} />;
    case "apple":
      return <Apple className={className} />;
    case "salad":
      return <Salad className={className} />;
    case "pill":
      return <Pill className={className} />;
    case "bed":
      return <Bed className={className} />;
    case "moon":
      return <Moon className={className} />;
    case "sun":
      return <Sun className={className} />;
    case "timer":
      return <Timer className={className} />;
    case "stethoscope":
      return <Stethoscope className={className} />;
    case "weight":
      return <Weight className={className} />;
    case "alarm-clock":
      return <AlarmClock className={className} />;
    case "thermometer":
      return <Thermometer className={className} />;
    case "wallet":
      return <Wallet className={className} />;
    case "banknote":
      return <Banknote className={className} />;
    case "landmark":
      return <Landmark className={className} />;
    case "piggy-bank":
      return <PiggyBank className={className} />;
    case "chart-line":
      return <ChartLine className={className} />;
    case "chart-column":
      return <ChartColumn className={className} />;
    case "trending-up":
      return <TrendingUp className={className} />;
    case "badge-dollar-sign":
      return <BadgeDollarSign className={className} />;
    case "receipt":
      return <Receipt className={className} />;
    case "building-2":
      return <Building2 className={className} />;
    case "handshake":
      return <Handshake className={className} />;
    case "circle-dollar-sign":
      return <CircleDollarSign className={className} />;
    case "chart-pie":
      return <ChartPie className={className} />;
    case "hand-coins":
      return <HandCoins className={className} />;
    case "scale":
      return <Scale className={className} />;
    case "store":
      return <Store className={className} />;
    case "factory":
      return <Factory className={className} />;
    case "gamepad-2":
      return <Gamepad2 className={className} />;
    case "clapperboard":
      return <Clapperboard className={className} />;
    case "film":
      return <Film className={className} />;
    case "music":
      return <Music className={className} />;
    case "camera":
      return <Camera className={className} />;
    case "tv":
      return <Tv className={className} />;
    case "radio":
      return <Radio className={className} />;
    case "palette":
      return <Palette className={className} />;
    case "drama":
      return <Drama className={className} />;
    case "guitar":
      return <Guitar className={className} />;
    case "popcorn":
      return <Popcorn className={className} />;
    case "podcast":
      return <Podcast className={className} />;
    case "mic":
      return <Mic className={className} />;
    case "image":
      return <Image className={className} />;
    case "puzzle":
      return <Puzzle className={className} />;
    case "dices":
      return <Dices className={className} />;
    case "utensils":
      return <Utensils className={className} />;
    case "cooking-pot":
      return <CookingPot className={className} />;
    case "shopping-cart":
      return <ShoppingCart className={className} />;
    case "shopping-bag":
      return <ShoppingBag className={className} />;
    case "house":
      return <House className={className} />;
    case "washing-machine":
      return <WashingMachine className={className} />;
    case "paw-print":
      return <PawPrint className={className} />;
    case "wrench":
      return <Wrench className={className} />;
    case "spray-can":
      return <SprayCan className={className} />;
    case "shirt":
      return <Shirt className={className} />;
    case "sofa":
      return <Sofa className={className} />;
    case "hammer":
      return <Hammer className={className} />;
    case "lamp":
      return <Lamp className={className} />;
    case "bath":
      return <Bath className={className} />;
    case "dog":
      return <Dog className={className} />;
    case "cat":
      return <Cat className={className} />;
    case "flower-2":
      return <Flower2 className={className} />;
    case "recycle":
      return <Recycle className={className} />;
    case "car":
      return <Car className={className} />;
    case "plane":
      return <Plane className={className} />;
    case "bus":
      return <Bus className={className} />;
    case "train-front":
      return <TrainFront className={className} />;
    case "ship":
      return <Ship className={className} />;
    case "map":
      return <Map className={className} />;
    case "compass":
      return <Compass className={className} />;
    case "mountain":
      return <Mountain className={className} />;
    case "tent":
      return <Tent className={className} />;
    case "map-pin":
      return <MapPin className={className} />;
    case "navigation":
      return <Navigation className={className} />;
    case "luggage":
      return <Luggage className={className} />;
    case "hotel":
      return <Hotel className={className} />;
    case "fuel":
      return <Fuel className={className} />;
    case "anchor":
      return <Anchor className={className} />;
    case "target":
      return <Target className={className} />;
    case "goal":
      return <Goal className={className} />;
    case "sparkles":
      return <Sparkles className={className} />;
    case "flame":
      return <Flame className={className} />;
    case "trophy":
      return <Trophy className={className} />;
    case "medal":
      return <Medal className={className} />;
    case "rocket":
      return <Rocket className={className} />;
    case "leaf":
      return <Leaf className={className} />;
    case "sunrise":
      return <Sunrise className={className} />;
    case "hourglass":
      return <Hourglass className={className} />;
    case "crown":
      return <Crown className={className} />;
    case "gem":
      return <Gem className={className} />;
    case "phone":
      return <Phone className={className} />;
    case "mail":
      return <Mail className={className} />;
    case "users":
      return <Users className={className} />;
    case "messages-square":
      return <MessagesSquare className={className} />;
    case "video":
      return <Video className={className} />;
    case "megaphone":
      return <Megaphone className={className} />;
    case "at-sign":
      return <AtSign className={className} />;
    case "bell":
      return <Bell className={className} />;
    case "star":
      return <Star className={className} />;
    case "flag":
      return <Flag className={className} />;
    case "bookmark":
      return <Bookmark className={className} />;
    case "clock":
      return <Clock className={className} />;
    case "calendar":
      return <Calendar className={className} />;
    case "circle-check":
      return <CircleCheck className={className} />;
    case "check":
      return <Check className={className} />;
    case "hash":
      return <Hash className={className} />;
    case "circle":
      return <Circle className={className} />;
    case "square":
      return <Square className={className} />;
    case "triangle":
      return <Triangle className={className} />;
    case "hexagon":
      return <Hexagon className={className} />;
    case "zap":
      return <Zap className={className} />;
    case "coffee":
      return <Coffee className={className} />;
    case "globe":
      return <Globe className={className} />;
    case "folder":
      return <Folder className={className} />;
    case "file-text":
      return <FileText className={className} />;
    case "clipboard":
      return <Clipboard className={className} />;
    case "settings":
      return <Settings className={className} />;
    case "search":
      return <Search className={className} />;
    case "gift":
      return <Gift className={className} />;
    case "smile":
      return <Smile className={className} />;
    default:
      return <CircleCheck className={className} />;
  }
}
